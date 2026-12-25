//! R10 hostile-review regression tests for `zc-ui` against the real `zc-registry`.
//!
//! Covers:
//! - Full screen-by-event state machine matrix & Esc / Death / Settings return paths
//! - Drawn geometry vs layout & hit-test zero-drift across viewports (320x240 to 8K & ultrawide)
//! - Inventory filter edge cases, 64-char cap, unicode/control rejection, scroll, target slot sync
//! - Settings exactness, zero float drift over 1,000+ steps, action-only-on-change
//! - Font 95-glyph distinctness, pixel-exact run-merge vs naive rasterizer, f32 overflow safety
//! - HUD boundary values, hostile `UiCtx` strict viewport bounds on all screens/viewports
//! - 1080p draw-list command count bounds (including full creative inventory + `expand_text`)

use std::collections::BTreeSet;

use zc_registry::{BlockStateId, Registry};
use zc_ui::{
    compute_death_layout, compute_help_layout, compute_inventory_layout, compute_pause_layout,
    compute_settings_layout, expand_text, glyph_bitmap, health_to_half_hearts, playback_fraction,
    rasterize_text, text_height, text_width, DrawCmd, PauseItem, Screen, UiAction, UiCtx, UiEvent,
    UiKey, UiSettings, UiState, DAY_LENGTH_PRESETS, FONT_CHAR_ADVANCE, FONT_FIRST_ASCII,
    FONT_GLYPH_COUNT, FONT_GLYPH_WIDTH, FONT_LAST_ASCII, FONT_LINE_HEIGHT, FOV_MAX, FOV_MIN,
    FOV_STEP, HOTBAR_SLOTS, MAX_SEARCH_CHARS, SENSITIVITY_MAX, SENSITIVITY_MIN, SENSITIVITY_STEP,
};

fn tile_mapper(id: BlockStateId) -> u16 {
    id.get().wrapping_mul(5).wrapping_add(2)
}

#[allow(clippy::cast_precision_loss)]
fn assert_cmds_within_viewport(label: &str, vw: u32, vh: u32, cmds: &[DrawCmd]) {
    let vwf = vw as f32;
    let vhf = vh as f32;
    for (i, cmd) in cmds.iter().enumerate() {
        match cmd {
            DrawCmd::Rect { x, y, w, h, color } => {
                assert!(
                    x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite(),
                    "{label}[{i}] non-finite Rect: ({x},{y},{w},{h})"
                );
                assert!(
                    *w >= 0.0 && *h >= 0.0,
                    "{label}[{i}] negative Rect size: ({w},{h})"
                );
                assert!(
                    *x >= -0.01 && *y >= -0.01 && *x + *w <= vwf + 0.01 && *y + *h <= vhf + 0.01,
                    "{label}[{i}] Rect OOB ({vw}x{vh}): x={x}, y={y}, w={w}, h={h}"
                );
                assert!(color.iter().all(|c| c.is_finite()));
            }
            DrawCmd::Tile { x, y, size, .. } => {
                assert!(
                    x.is_finite() && y.is_finite() && size.is_finite() && *size >= 0.0,
                    "{label}[{i}] invalid Tile: ({x},{y},{size})"
                );
                assert!(
                    *x >= -0.01
                        && *y >= -0.01
                        && *x + *size <= vwf + 0.01
                        && *y + *size <= vhf + 0.01,
                    "{label}[{i}] Tile OOB ({vw}x{vh}): x={x}, y={y}, size={size}"
                );
            }
            DrawCmd::Text {
                x, y, scale, color, ..
            } => {
                assert!(
                    x.is_finite() && y.is_finite() && scale.is_finite() && *scale >= 0.0,
                    "{label}[{i}] invalid Text: ({x},{y},{scale})"
                );
                assert!(color.iter().all(|c| c.is_finite()));
            }
        }
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn state_machine_full_screen_by_event_matrix() {
    let reg = Registry::builtin();
    let ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);

    let all_keys = [
        UiKey::Up,
        UiKey::Down,
        UiKey::Left,
        UiKey::Right,
        UiKey::Enter,
        UiKey::Escape,
        UiKey::Tab,
        UiKey::Char('a'),
        UiKey::Char('1'),
        UiKey::Char('0'),
        UiKey::Backspace,
    ];

    // Screen::None: only Escape opens Pause; every other key/click/move is a no-op.
    for key in all_keys {
        let mut ui = UiState::new();
        let act = ui.handle(UiEvent::Key(key), &ctx);
        if key == UiKey::Escape {
            assert_eq!(act, UiAction::OpenScreen(Screen::Pause));
            assert_eq!(ui.screen, Screen::Pause);
        } else {
            assert_eq!(act, UiAction::None, "None + {key:?}");
            assert_eq!(ui.screen, Screen::None, "None + {key:?}");
        }
    }
    {
        let mut ui = UiState::new();
        assert_eq!(
            ui.handle(UiEvent::Click { x: 640.0, y: 360.0 }, &ctx),
            UiAction::None
        );
        assert_eq!(
            ui.handle(UiEvent::MouseMove { x: 640.0, y: 360.0 }, &ctx),
            UiAction::None
        );
        assert_eq!(ui.screen, Screen::None);
    }

    // Screen::Death: cannot be escaped by Escape or any key except Enter;
    // outside click does nothing; only Enter or Respawn button click respawns.
    for key in all_keys {
        let mut ui = UiState::new();
        ui.open_screen(Screen::Death);
        let act = ui.handle(UiEvent::Key(key), &ctx);
        if key == UiKey::Enter {
            assert_eq!(act, UiAction::Respawn);
            assert_eq!(ui.screen, Screen::None);
        } else {
            assert_eq!(act, UiAction::None, "Death + {key:?}");
            assert_eq!(ui.screen, Screen::Death, "Death must not exit on {key:?}");
        }
    }
    {
        let mut ui = UiState::new();
        ui.open_screen(Screen::Death);
        assert_eq!(
            ui.handle(UiEvent::Click { x: 1.0, y: 1.0 }, &ctx),
            UiAction::None
        );
        assert_eq!(ui.screen, Screen::Death);
    }

    // Screen::Settings: Escape returns to Pause; Enter on non-Back rows is None;
    // Enter on Back row returns to Pause.
    {
        let mut ui = UiState::new();
        ui.open_screen(Screen::Settings);
        assert_eq!(ui.handle(UiEvent::Key(UiKey::Enter), &ctx), UiAction::None);
        assert_eq!(ui.screen, Screen::Settings);
        assert_eq!(
            ui.handle(UiEvent::Key(UiKey::Escape), &ctx),
            UiAction::OpenScreen(Screen::Pause)
        );
        assert_eq!(ui.screen, Screen::Pause);
    }
    {
        let mut ui = UiState::new();
        ui.open_screen(Screen::Settings);
        // Up from 0 wraps to Back (index 3).
        assert_eq!(ui.handle(UiEvent::Key(UiKey::Up), &ctx), UiAction::None);
        assert_eq!(ui.settings_selected(), 3);
        assert_eq!(
            ui.handle(UiEvent::Key(UiKey::Enter), &ctx),
            UiAction::OpenScreen(Screen::Pause)
        );
        assert_eq!(ui.screen, Screen::Pause);
    }

    // Screen::Help: Escape and Enter both return to Pause; other keys are no-ops.
    for key in all_keys {
        let mut ui = UiState::new();
        ui.open_screen(Screen::Help);
        let act = ui.handle(UiEvent::Key(key), &ctx);
        if matches!(key, UiKey::Escape | UiKey::Enter) {
            assert_eq!(act, UiAction::OpenScreen(Screen::Pause));
            assert_eq!(ui.screen, Screen::Pause);
        } else {
            assert_eq!(act, UiAction::None, "Help + {key:?}");
            assert_eq!(ui.screen, Screen::Help, "Help + {key:?}");
        }
    }

    // Screen::Pause: Escape resumes to None; Left/Right/Char/Backspace are no-ops.
    for key in [
        UiKey::Left,
        UiKey::Right,
        UiKey::Char('x'),
        UiKey::Backspace,
    ] {
        let mut ui = UiState::new();
        ui.open_screen(Screen::Pause);
        assert_eq!(ui.handle(UiEvent::Key(key), &ctx), UiAction::None);
        assert_eq!(ui.screen, Screen::Pause);
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn layout_vs_drawn_geometry_hit_test_zero_drift_across_viewports() {
    let reg = Registry::builtin();
    let viewports = [
        (320, 240),
        (640, 480),
        (1280, 720),
        (1920, 1080),
        (2560, 1080),
        (3440, 1440),
        (5120, 1440),
        (7680, 4320),
    ];

    for (vw, vh) in viewports {
        let ctx = UiCtx::new(vw, vh, &reg, &tile_mapper);

        // 1. Pause: verify every item rect appears verbatim in draw() output and clicks match.
        {
            let layout = compute_pause_layout(vw, vh);
            assert!(layout.valid);
            let mut ui = UiState::new();
            ui.open_screen(Screen::Pause);
            let mut cmds = Vec::new();
            ui.draw(&ctx, &mut cmds);
            let expected_actions = [
                UiAction::Resume,
                UiAction::Save,
                UiAction::Load,
                UiAction::ToggleRecord,
                UiAction::TogglePlayback,
                UiAction::OpenScreen(Screen::Inventory),
                UiAction::OpenScreen(Screen::Settings),
                UiAction::OpenScreen(Screen::Help),
                UiAction::Quit,
            ];
            for (i, rect) in layout.items.iter().enumerate() {
                let drawn = cmds.iter().any(|c| match c {
                    DrawCmd::Rect { x, y, w, h, .. } => {
                        (*x - rect.x).abs() < 1e-4
                            && (*y - rect.y).abs() < 1e-4
                            && (*w - rect.w).abs() < 1e-4
                            && (*h - rect.h).abs() < 1e-4
                    }
                    _ => false,
                });
                assert!(drawn, "Pause item {i} rect not drawn at {vw}x{vh}");
                ui.open_screen(Screen::Pause);
                let (cx, cy) = rect.center();
                let _ = ui.handle(UiEvent::MouseMove { x: cx, y: cy }, &ctx);
                assert_eq!(ui.pause_selected(), i, "Pause hover drift at {vw}x{vh}");
                assert_eq!(
                    ui.handle(UiEvent::Click { x: cx, y: cy }, &ctx),
                    expected_actions[i],
                    "Pause click drift for item {i} at {vw}x{vh}"
                );
            }
        }

        // 2. Settings: verify -/+ buttons and Back button are drawn and clickable.
        {
            let layout = compute_settings_layout(vw, vh);
            let mut ui = UiState::new();
            ui.open_screen(Screen::Settings);
            let mut cmds = Vec::new();
            ui.draw(&ctx, &mut cmds);
            for i in 0..3 {
                for &(btn, is_plus) in &[
                    (layout.minus_buttons[i], false),
                    (layout.plus_buttons[i], true),
                ] {
                    let drawn = cmds.iter().any(|c| match c {
                        DrawCmd::Rect { x, y, w, h, .. } => {
                            (*x - btn.x).abs() < 1e-4
                                && (*y - btn.y).abs() < 1e-4
                                && (*w - btn.w).abs() < 1e-4
                                && (*h - btn.h).abs() < 1e-4
                        }
                        _ => false,
                    });
                    assert!(drawn, "Settings step btn {i} not drawn at {vw}x{vh}");
                    let (cx, cy) = btn.center();
                    let act = ui.handle(UiEvent::Click { x: cx, y: cy }, &ctx);
                    assert_ne!(
                        act,
                        UiAction::None,
                        "Settings click failed row {i} plus={is_plus} at {vw}x{vh}"
                    );
                }
            }
            let (bx, by) = layout.rows[3].center();
            assert_eq!(
                ui.handle(UiEvent::Click { x: bx, y: by }, &ctx),
                UiAction::OpenScreen(Screen::Pause)
            );
        }

        // 3. Inventory: verify every visible cell tile & hotbar slot is drawn and clicks exact block/slot.
        {
            let mut ui = UiState::new();
            ui.open_screen(Screen::Inventory);
            let entries = ui.filtered_inventory_entries(&reg);
            let layout = compute_inventory_layout(vw, vh, entries.len(), 0);
            let mut cmds = Vec::new();
            ui.draw(&ctx, &mut cmds);

            let visible_limit = (layout.cols * layout.visible_rows).min(entries.len());
            for (idx, &(expected_state, _)) in entries.iter().enumerate().take(visible_limit) {
                let rect = layout
                    .cell_rect_for_index(idx)
                    .expect("visible cell must have rect");
                let drawn = cmds.iter().any(|c| match c {
                    DrawCmd::Rect { x, y, w, h, .. } => {
                        (*x - rect.x).abs() < 1e-4
                            && (*y - rect.y).abs() < 1e-4
                            && (*w - rect.w).abs() < 1e-4
                            && (*h - rect.h).abs() < 1e-4
                    }
                    _ => false,
                });
                assert!(drawn, "Inventory cell {idx} not drawn at {vw}x{vh}");
                let (cx, cy) = rect.center();
                let _ = ui.handle(UiEvent::MouseMove { x: cx, y: cy }, &ctx);
                assert_eq!(ui.inventory_selected(), idx);
                assert_eq!(
                    ui.handle(UiEvent::Click { x: cx, y: cy }, &ctx),
                    UiAction::PickBlock {
                        state: expected_state
                    },
                    "Inventory cell {idx} click drift at {vw}x{vh}"
                );
            }
            for (slot, rect) in layout.hotbar_slots.iter().enumerate().take(HOTBAR_SLOTS) {
                let (hx, hy) = rect.center();
                #[allow(clippy::cast_possible_truncation)]
                let expected = UiAction::SelectSlot(slot as u8);
                assert_eq!(
                    ui.handle(UiEvent::Click { x: hx, y: hy }, &ctx),
                    expected,
                    "Inventory hotbar slot {slot} drift at {vw}x{vh}"
                );
            }
        }

        // 4. Death & Help buttons.
        {
            let dlayout = compute_death_layout(vw, vh);
            let mut ui = UiState::new();
            ui.open_screen(Screen::Death);
            let (rx, ry) = dlayout.respawn_button.center();
            assert_eq!(
                ui.handle(UiEvent::Click { x: rx, y: ry }, &ctx),
                UiAction::Respawn
            );

            let hlayout = compute_help_layout(vw, vh);
            ui.open_screen(Screen::Help);
            let (bx, by) = hlayout.back_button.center();
            assert_eq!(
                ui.handle(UiEvent::Click { x: bx, y: by }, &ctx),
                UiAction::OpenScreen(Screen::Pause)
            );
        }
    }
}

#[test]
fn inventory_edge_cases_filter_unicode_cap_shrink_scroll_air_target_slot() {
    // 1. Air-only registry: impossible to pick air.
    let empty_reg = Registry::builder().build();
    let empty_ctx = UiCtx::new(1280, 720, &empty_reg, &tile_mapper);
    let mut ui = UiState::new();
    ui.open_screen(Screen::Inventory);
    assert_eq!(ui.filtered_inventory_entries(&empty_reg).len(), 0);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Enter), &empty_ctx),
        UiAction::None
    );

    // 2. Real builtin registry: air excluded, unicode/control ignored, 64-char cap enforced.
    let reg = Registry::builtin();
    assert_eq!(reg.len(), 164);
    let mut ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    ctx.selected_slot = 255; // hostile out-of-range slot clamps to 8
    ui.open_screen(Screen::Inventory);
    assert_eq!(ui.inventory_target_slot(&ctx), 8);
    assert_eq!(ui.filtered_inventory_entries(&reg).len(), 127); // 164 - air - snowy - 8 axis - 27 leaves states

    // Non-ASCII and control characters are ignored.
    for bad in [
        '\0',
        '\n',
        '\r',
        '\t',
        '\x1b',
        '\u{00E9}',
        '\u{1F600}',
        '中',
    ] {
        assert_eq!(
            ui.handle(UiEvent::Key(UiKey::Char(bad)), &ctx),
            UiAction::None
        );
    }
    assert_eq!(ui.inventory_search(), "");

    // '0' types into search even when digit-search mode is OFF (only '1'..='9' select slots).
    assert!(!ui.inventory_search_digits());
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Char('0')), &ctx),
        UiAction::None
    );
    assert_eq!(ui.inventory_search(), "0");
    ui.handle(UiEvent::Key(UiKey::Backspace), &ctx);
    assert_eq!(ui.inventory_search(), "");

    // Target slot persists within Inventory session across filter and pick.
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Char('5')), &ctx),
        UiAction::SelectSlot(4)
    );
    assert_eq!(ui.inventory_target_slot(&ctx), 4);
    ui.handle(UiEvent::Key(UiKey::Char('s')), &ctx);
    assert_eq!(ui.inventory_target_slot(&ctx), 4);
    let pick = ui.handle(UiEvent::Key(UiKey::Enter), &ctx);
    assert!(matches!(pick, UiAction::PickBlock { state } if !state.is_air()));
    assert_eq!(ui.inventory_target_slot(&ctx), 4);

    // Reopening Inventory syncs target slot back to host ctx.selected_slot (M3 regression).
    ctx.selected_slot = 1;
    ui.open_screen(Screen::Inventory);
    assert_eq!(ui.inventory_target_slot(&ctx), 1);

    // 64-character search cap.
    ui.handle(UiEvent::Key(UiKey::Backspace), &ctx); // clear 's'
    for _ in 0..(MAX_SEARCH_CHARS + 20) {
        ui.handle(UiEvent::Key(UiKey::Char('a')), &ctx);
    }
    assert_eq!(ui.inventory_search().len(), MAX_SEARCH_CHARS);

    // Selection clamps cleanly when filter shrinks.
    for _ in 0..MAX_SEARCH_CHARS {
        ui.handle(UiEvent::Key(UiKey::Backspace), &ctx);
    }
    for _ in 0..40 {
        ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    }
    assert!(ui.inventory_selected() > 0);
    // Narrow to "bedrock" (1 match).
    for ch in "bedrock".chars() {
        ui.handle(UiEvent::Key(UiKey::Char(ch)), &ctx);
    }
    assert_eq!(ui.filtered_inventory_entries(&reg).len(), 1);
    assert_eq!(ui.inventory_selected(), 0);
    assert_eq!(ui.inventory_scroll_row(), 0);
}

#[test]
fn settings_clamp_step_exactness_float_drift_and_action_only_on_change() {
    let reg = Registry::builtin();
    let mut ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    let mut ui = UiState::new();
    ui.open_screen(Screen::Settings);

    // 1,000+ FOV round-trip steps: zero float drift, exact bounds, None at limits.
    ctx.settings.fov_deg = FOV_MIN;
    for _ in 0..100 {
        while let UiAction::SetFov(v) = ui.handle(UiEvent::Key(UiKey::Right), &ctx) {
            ctx.settings.fov_deg = v;
        }
        assert_eq!(ctx.settings.fov_deg.to_bits(), FOV_MAX.to_bits());
        assert_eq!(ui.handle(UiEvent::Key(UiKey::Right), &ctx), UiAction::None);

        while let UiAction::SetFov(v) = ui.handle(UiEvent::Key(UiKey::Left), &ctx) {
            ctx.settings.fov_deg = v;
        }
        assert_eq!(ctx.settings.fov_deg.to_bits(), FOV_MIN.to_bits());
        assert_eq!(ui.handle(UiEvent::Key(UiKey::Left), &ctx), UiAction::None);
    }
    assert_eq!((FOV_MIN + FOV_STEP * 10.0).to_bits(), FOV_MAX.to_bits());

    // 1,000+ Sensitivity round-trip steps: zero float drift, exact bounds, None at limits.
    ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    ctx.settings.sensitivity = SENSITIVITY_MIN;
    for _ in 0..150 {
        while let UiAction::SetSensitivity(v) = ui.handle(UiEvent::Key(UiKey::Right), &ctx) {
            ctx.settings.sensitivity = v;
        }
        assert_eq!(
            ctx.settings.sensitivity.to_bits(),
            SENSITIVITY_MAX.to_bits()
        );
        assert_eq!(ui.handle(UiEvent::Key(UiKey::Right), &ctx), UiAction::None);

        while let UiAction::SetSensitivity(v) = ui.handle(UiEvent::Key(UiKey::Left), &ctx) {
            ctx.settings.sensitivity = v;
        }
        assert_eq!(
            ctx.settings.sensitivity.to_bits(),
            SENSITIVITY_MIN.to_bits()
        );
        assert_eq!(ui.handle(UiEvent::Key(UiKey::Left), &ctx), UiAction::None);
    }
    assert_eq!(
        (SENSITIVITY_MIN + SENSITIVITY_STEP * 6.0).to_bits(),
        SENSITIVITY_MAX.to_bits()
    );

    // Day length preset walk and boundary None.
    ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    ctx.settings.day_length_ticks = DAY_LENGTH_PRESETS[0];
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Left), &ctx), UiAction::None);
    for &expected in &DAY_LENGTH_PRESETS[1..] {
        assert_eq!(
            ui.handle(UiEvent::Key(UiKey::Right), &ctx),
            UiAction::SetDayLength(expected)
        );
        ctx.settings.day_length_ticks = expected;
    }
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Right), &ctx), UiAction::None);
}

#[test]
fn font_all_95_glyphs_distinct_run_merge_exact_vs_naive_and_overflow_safe() {
    // All 95 printable ASCII glyphs must be pairwise distinct and fit in 5 columns.
    let mut unique = BTreeSet::new();
    for code in FONT_FIRST_ASCII..=FONT_LAST_ASCII {
        let ch = char::from(code);
        let bmp = glyph_bitmap(ch);
        assert!(unique.insert(bmp), "duplicate glyph bitmap for '{ch}'");
        for row in bmp {
            assert_eq!(row & !0x1F, 0);
        }
        if ch == ' ' {
            assert_eq!(bmp, [0; 7]);
        } else {
            assert_ne!(bmp, [0; 7]);
        }
    }
    assert_eq!(unique.len(), FONT_GLYPH_COUNT);

    // Exact pixel-for-pixel equivalence between run-merged rasterize_text and naive rasterizer.
    let sample: String = (FONT_FIRST_ASCII..=FONT_LAST_ASCII)
        .map(char::from)
        .collect::<String>()
        + "\nHello\r\n\nWorld!\n";
    let mut merged = Vec::new();
    rasterize_text(0.0, 0.0, 1.0, &sample, [1.0; 4], &mut merged);

    let mut merged_pixels = BTreeSet::<(i32, i32)>::new();
    for cmd in &merged {
        if let DrawCmd::Rect { x, y, w, h, .. } = *cmd {
            assert!((h - 1.0).abs() < 1e-6);
            #[allow(clippy::cast_possible_truncation)]
            let (xi, yi, wi) = (x as i32, y as i32, w as i32);
            assert!(wi >= 1);
            for dx in 0..wi {
                assert!(
                    merged_pixels.insert((xi + dx, yi)),
                    "overlapping/duplicate pixel at ({}, {yi})",
                    xi + dx
                );
            }
        }
    }

    let mut naive_pixels = BTreeSet::<(i32, i32)>::new();
    for (line_idx, line) in sample.split('\n').enumerate() {
        let mut cx = 0_i32;
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
        let ly = (line_idx as i32) * (FONT_LINE_HEIGHT as i32);
        for ch in line.chars() {
            if ch == '\r' {
                continue;
            }
            let rows = glyph_bitmap(ch);
            for (r, &bits) in rows.iter().enumerate() {
                for c in 0..FONT_GLYPH_WIDTH {
                    if (bits & (1u8 << (FONT_GLYPH_WIDTH - 1 - c))) != 0 {
                        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
                        naive_pixels.insert((cx + c as i32, ly + r as i32));
                    }
                }
            }
            #[allow(clippy::cast_possible_wrap)]
            {
                cx += FONT_CHAR_ADVANCE as i32;
            }
        }
    }
    assert_eq!(merged_pixels, naive_pixels);
    assert!(merged.len() < naive_pixels.len());

    // Overflow safety on huge finite scale / coordinates (M4 regression).
    assert_eq!(text_width("AB", f32::MAX), 0.0);
    assert_eq!(text_height(f32::MAX), 0.0);
    let mut overflow_out = Vec::new();
    rasterize_text(0.0, 0.0, f32::MAX, "A", [1.0; 4], &mut overflow_out);
    assert_eq!(overflow_out.len(), 0);
    rasterize_text(f32::MAX, 0.0, 1.0, "AB", [1.0; 4], &mut overflow_out);
    for cmd in &overflow_out {
        if let DrawCmd::Rect { x, y, w, h, .. } = cmd {
            assert!(x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite());
        }
    }
}

#[test]
fn hud_boundary_values_and_hostile_ctx_strict_viewport_bounds() {
    // Health boundaries.
    assert_eq!(health_to_half_hearts(f32::NAN), 0);
    assert_eq!(health_to_half_hearts(f32::NEG_INFINITY), 0);
    assert_eq!(health_to_half_hearts(f32::INFINITY), 0);
    assert_eq!(health_to_half_hearts(-10.0), 0);
    assert_eq!(health_to_half_hearts(-0.0), 0);
    assert_eq!(health_to_half_hearts(0.0), 0);
    assert_eq!(health_to_half_hearts(0.001), 1);
    assert_eq!(health_to_half_hearts(0.5), 1);
    assert_eq!(health_to_half_hearts(1.0), 1);
    assert_eq!(health_to_half_hearts(1.001), 2);
    assert_eq!(health_to_half_hearts(19.5), 20);
    assert_eq!(health_to_half_hearts(20.0), 20);
    assert_eq!(health_to_half_hearts(25.0), 20);
    assert_eq!(health_to_half_hearts(f32::MAX), 20);

    // Playback fraction boundaries.
    assert_eq!(playback_fraction(0, 0), 0.0);
    assert_eq!(playback_fraction(u64::MAX, 0), 0.0);
    assert_eq!(playback_fraction(0, u64::MAX), 0.0);
    assert_eq!(playback_fraction(u64::MAX, u64::MAX), 1.0);
    assert!((playback_fraction(25, 100) - 0.25).abs() < 1e-6);
    assert_eq!(playback_fraction(150, 100), 1.0);

    // Hostile UiCtx across tiny, standard, ultrawide, and 8K viewports:
    // zero OOB, negative-size, or non-finite draw commands (M1, M2, m1 regression).
    let reg = Registry::builtin();
    let long_cmd = "x".repeat(250);
    let multiline_toast = "Line 1\nLine 2\nLine 3\nLine 4\n".repeat(10);
    let viewports = [
        (1, 1),
        (64, 64),
        (200, 600),
        (320, 240),
        (1280, 720),
        (1920, 1080),
        (3440, 1440),
        (7680, 4320),
    ];

    for (vw, vh) in viewports {
        let mut ctx = UiCtx::new(vw, vh, &reg, &tile_mapper);
        ctx.show_debug = true;
        ctx.fps = f32::MAX;
        ctx.position = [1e300, -1e300, f64::NAN];
        ctx.seed = u64::MAX;
        ctx.day_ticks = u64::MAX;
        ctx.recording = true;
        ctx.record_ticks = u64::MAX;
        ctx.playback = true;
        ctx.playback_tick = u64::MAX;
        ctx.playback_duration = u64::MAX;
        ctx.command_input = Some(&long_cmd);
        ctx.toast = Some(&multiline_toast);
        ctx.health = f32::NAN;
        ctx.selected_slot = 255;
        ctx.settings = UiSettings {
            fov_deg: f32::INFINITY,
            sensitivity: f32::NEG_INFINITY,
            day_length_ticks: u64::MAX,
        };

        for screen in [
            Screen::None,
            Screen::Pause,
            Screen::Inventory,
            Screen::Settings,
            Screen::Death,
            Screen::Help,
        ] {
            let mut ui = UiState::new();
            ui.open_screen(screen);
            if screen == Screen::Inventory {
                for _ in 0..MAX_SEARCH_CHARS {
                    ui.handle(UiEvent::Key(UiKey::Char('w')), &ctx);
                }
            }
            let mut cmds = Vec::new();
            ui.draw(&ctx, &mut cmds);
            let label = format!("HOSTILE {screen:?}@{vw}x{vh}");
            assert_cmds_within_viewport(&label, vw, vh, &cmds);
            let expanded = expand_text(&cmds);
            assert_cmds_within_viewport(&format!("{label} expanded"), vw, vh, &expanded);
        }
    }
}

#[test]
fn performance_1080p_draw_list_counts_bounded() {
    let reg = Registry::builtin();
    let mut ctx = UiCtx::new(1920, 1080, &reg, &tile_mapper);
    ctx.show_debug = true;
    ctx.fps = 60.0;
    ctx.position = [12.5, 64.0, -3.2];
    ctx.seed = 42;
    ctx.day_ticks = 6_000;
    ctx.recording = true;
    ctx.record_ticks = 1_234;
    ctx.playback = true;
    ctx.playback_tick = 250;
    ctx.playback_duration = 1_000;
    ctx.command_input = Some("/tp 0 64 0");
    ctx.toast = Some("World saved");

    let mut ui = UiState::new();
    ui.open_screen(Screen::Inventory);
    let mut inv_cmds = Vec::new();
    ui.draw(&ctx, &mut inv_cmds);
    let inv_expanded = expand_text(&inv_cmds);
    let inv_tiles = inv_cmds
        .iter()
        .filter(|c| matches!(c, DrawCmd::Tile { .. }))
        .count();
    assert_eq!(inv_tiles, 96, "1080p full inventory should show 12x8 tiles");
    assert!(
        inv_cmds.len() <= 250,
        "1080p inventory raw cmds too high: {}",
        inv_cmds.len()
    );
    assert!(
        inv_expanded.len() <= 1_000,
        "1080p inventory expanded cmds too high: {}",
        inv_expanded.len()
    );

    // Ensure all other screens at 1080p stay strictly bounded.
    for (screen, max_expanded) in [
        (Screen::None, 800_usize),
        (Screen::Pause, 800),
        (Screen::Settings, 700),
        (Screen::Death, 250),
        (Screen::Help, 2_200),
    ] {
        ui.open_screen(screen);
        let mut cmds = Vec::new();
        ui.draw(&ctx, &mut cmds);
        let expanded = expand_text(&cmds);
        assert!(
            expanded.len() <= max_expanded,
            "1080p {screen:?} expanded={} > {max_expanded}",
            expanded.len()
        );
        assert_cmds_within_viewport(&format!("1080p {screen:?}"), 1920, 1080, &expanded);
    }
    let _ = PauseItem::ALL;
}
