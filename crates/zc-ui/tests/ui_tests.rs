//! Integration tests for `zc-ui` covering font, layout, hit-testing,
//! pause, inventory, settings, death, help, HUD extras, draw-list snapshots,
//! and extreme viewports (`0x0`, `320x240`, `1280x720`, `7680x4320`).

use zc_registry::{BlockStateId, Registry};
use zc_ui::{
    compute_death_layout, compute_help_layout, compute_hud_layout, compute_inventory_layout,
    compute_pause_layout, compute_settings_layout, expand_text, expand_text_into, glyph_bitmap,
    health_to_half_hearts, playback_fraction, rasterize_text, text_height, text_width, DrawCmd,
    LayoutRect, PauseItem, Screen, UiAction, UiCtx, UiEvent, UiKey, UiSettings, UiState,
    DAY_LENGTH_PRESETS, FONT_FIRST_ASCII, FONT_LAST_ASCII, FOV_MAX, FOV_MIN, FOV_STEP, HEART_COUNT,
    HELP_LINES, SENSITIVITY_MAX, SENSITIVITY_MIN, SENSITIVITY_STEP,
};

fn tile_mapper(id: BlockStateId) -> u16 {
    id.get().wrapping_mul(3).wrapping_add(1)
}

fn assert_all_cmds_finite(cmds: &[DrawCmd]) {
    for cmd in cmds {
        match cmd {
            DrawCmd::Rect { x, y, w, h, color } => {
                assert!(x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite());
                assert!(*w >= 0.0 && *h >= 0.0);
                for c in color {
                    assert!(c.is_finite());
                }
            }
            DrawCmd::Tile { x, y, size, .. } => {
                assert!(x.is_finite() && y.is_finite() && size.is_finite());
                assert!(*size >= 0.0);
            }
            DrawCmd::Text {
                x, y, scale, color, ..
            } => {
                assert!(x.is_finite() && y.is_finite() && scale.is_finite());
                assert!(*scale >= 0.0);
                for c in color {
                    assert!(c.is_finite());
                }
            }
        }
    }
}

#[test]
fn font_width_exact_and_edge_cases() {
    assert_eq!(text_width("", 2.0), 0.0);
    assert_eq!(text_width("A", 1.0), 5.0);
    assert_eq!(text_width("A", 2.0), 10.0);
    assert_eq!(text_width("AB", 1.0), 11.0);
    assert_eq!(text_width("Hello", 3.0), (5.0 * 6.0 - 1.0) * 3.0);
    assert_eq!(text_width("Hi\nWorld!", 2.0), (6.0 * 6.0 - 1.0) * 2.0);
    assert_eq!(text_width("Test", 0.0), 0.0);
    assert_eq!(text_width("Test", -2.0), 0.0);
    assert_eq!(text_width("Test", f32::NAN), 0.0);
    assert_eq!(text_height(2.0), 14.0);
    assert_eq!(text_height(0.0), 0.0);
    assert_eq!(text_height(f32::INFINITY), 0.0);
}

#[test]
fn font_unknown_char_maps_to_question_mark_and_all_ascii_valid() {
    let q = glyph_bitmap('?');
    assert_ne!(q, [0; 7]);
    assert_eq!(glyph_bitmap('\t'), q);
    assert_eq!(glyph_bitmap('\x07'), q);
    assert_eq!(glyph_bitmap('\u{00E9}'), q);
    assert_eq!(glyph_bitmap('\u{1F600}'), q);
    assert_eq!(glyph_bitmap(' '), [0; 7]);

    for code in FONT_FIRST_ASCII..=FONT_LAST_ASCII {
        let ch = char::from(code);
        let rows = glyph_bitmap(ch);
        for row in rows {
            assert_eq!(row & !0x1F, 0, "glyph '{ch}' has bits outside 5 columns");
        }
        if ch != ' ' {
            assert_ne!(rows, [0; 7], "printable glyph '{ch}' should not be blank");
        }
    }
}

#[test]
fn font_run_merge_count_bound_and_determinism() {
    let line = "FPS:60 XYZ:12.5,64.0,-3.2";
    let mut naive_pixels: usize = 0;
    for ch in line.chars() {
        for row in glyph_bitmap(ch) {
            naive_pixels += row.count_ones() as usize;
        }
    }

    let mut runs = Vec::new();
    rasterize_text(10.0, 20.0, 2.0, line, [1.0, 1.0, 1.0, 1.0], &mut runs);
    assert_ne!(runs.len(), 0);
    // Horizontal run-merging must strictly reduce quad count vs naive per-pixel
    // and stay well under 250 rects for a 25-char line (never thousands).
    assert!(
        runs.len() < naive_pixels,
        "expected run-merged {} < naive {}",
        runs.len(),
        naive_pixels
    );
    assert!(
        runs.len() < 250,
        "too many rects for 25-char line: {}",
        runs.len()
    );

    // Solid horizontal strokes like "-----" merge to 1 rect per char.
    let mut dashes = Vec::new();
    rasterize_text(0.0, 0.0, 2.0, "-----", [1.0; 4], &mut dashes);
    assert_eq!(dashes.len(), 5);

    // Determinism & painter's order preservation in expand_text.
    let cmds = vec![
        DrawCmd::Rect {
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 50.0,
            color: [0.1, 0.1, 0.1, 1.0],
        },
        DrawCmd::Tile {
            x: 4.0,
            y: 4.0,
            size: 16.0,
            tile_id: 7,
        },
        DrawCmd::Text {
            x: 24.0,
            y: 6.0,
            scale: 2.0,
            text: "Hello!".to_string(),
            color: [1.0, 1.0, 1.0, 1.0],
        },
    ];
    let first = expand_text(&cmds);
    let second = expand_text(&cmds);
    assert_eq!(first, second);
    assert!(first.iter().all(|c| !matches!(c, DrawCmd::Text { .. })));
    assert_eq!(first[0], cmds[0]);
    assert_eq!(first[1], cmds[1]);
    assert!(first.len() > 2);
}

#[test]
fn pause_keyboard_wrap_navigation_hover_and_click_actions() {
    let reg = Registry::builtin();
    let ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    let mut ui = UiState::new();

    // Open pause via Escape from Screen::None.
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Escape), &ctx),
        UiAction::OpenScreen(Screen::Pause)
    );
    assert_eq!(ui.screen, Screen::Pause);
    assert_eq!(ui.pause_selected(), 0);

    // Up from 0 wraps to last item (Quit = 8).
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Up), &ctx), UiAction::None);
    assert_eq!(ui.pause_selected(), PauseItem::ALL.len() - 1);

    // Down from last wraps back to 0.
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Down), &ctx), UiAction::None);
    assert_eq!(ui.pause_selected(), 0);

    // Tab advances selection.
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Tab), &ctx), UiAction::None);
    assert_eq!(ui.pause_selected(), 1);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Enter), &ctx), UiAction::Save);

    // Hover and click centre of every pause item using the shared layout.
    let layout = compute_pause_layout(ctx.viewport_width, ctx.viewport_height);
    assert!(layout.valid);
    let expected = [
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
    for (i, exp) in expected.iter().enumerate() {
        ui.open_screen(Screen::Pause);
        let (cx, cy) = layout.items[i].center();
        assert_eq!(
            ui.handle(UiEvent::MouseMove { x: cx, y: cy }, &ctx),
            UiAction::None
        );
        assert_eq!(ui.pause_selected(), i);
        assert_eq!(ui.handle(UiEvent::Click { x: cx, y: cy }, &ctx), *exp);
    }

    // Escape from Pause resumes.
    ui.open_screen(Screen::Pause);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Escape), &ctx),
        UiAction::Resume
    );
    assert_eq!(ui.screen, Screen::None);
}

#[test]
fn inventory_filter_pick_slot_keys_scroll_and_empty_filter_safe() {
    let reg = Registry::builtin();
    let ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    let mut ui = UiState::new();
    ui.open_screen(Screen::Inventory);

    // Items listed, not state variants: air, snowy grass, 8 log-axis
    // and 27 leaves states are skipped.
    let all_entries = ui.filtered_inventory_entries(&reg);
    assert_eq!(all_entries.len(), reg.len() - 388);
    assert!(all_entries.iter().all(|(id, _)| !id.is_air()));

    // Number keys 1..=9 select target hotbar slots 0..=8.
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Char('4')), &ctx),
        UiAction::SelectSlot(3)
    );
    assert_eq!(ui.inventory_target_slot(&ctx), 3);
    assert_eq!(ui.inventory_search(), "");

    // Clicking hotbar slot 9 in inventory layout selects slot 8.
    let full_layout = compute_inventory_layout(1280, 720, all_entries.len(), 0);
    let (hx, hy) = full_layout.hotbar_slots[8].center();
    assert_eq!(
        ui.handle(UiEvent::Click { x: hx, y: hy }, &ctx),
        UiAction::SelectSlot(8)
    );
    assert_eq!(ui.inventory_target_slot(&ctx), 8);

    // Clicking a specific visible cell yields that exact cell's BlockStateId.
    let target_idx = 5.min(all_entries.len() - 1);
    let cell_rect = full_layout
        .cell_rect_for_index(target_idx)
        .expect("cell 5 should be visible at 1280x720");
    let (cx, cy) = cell_rect.center();
    assert_eq!(
        ui.handle(UiEvent::Click { x: cx, y: cy }, &ctx),
        UiAction::PickBlock {
            state: all_entries[target_idx].0
        }
    );

    // Search filter narrows results (case-insensitive substring on key).
    for ch in ['O', 'a', 'k'] {
        assert_eq!(
            ui.handle(UiEvent::Key(UiKey::Char(ch)), &ctx),
            UiAction::None
        );
    }
    let oak_entries = ui.filtered_inventory_entries(&reg);
    assert_ne!(oak_entries.len(), 0);
    assert!(oak_entries.len() < all_entries.len());
    assert!(oak_entries.iter().all(|(_, k)| k.contains("oak")));

    // Arrow Right + Enter picks the second oak entry.
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Right), &ctx), UiAction::None);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Enter), &ctx),
        UiAction::PickBlock {
            state: oak_entries[1].0
        }
    );

    // Empty filter result is completely safe.
    for ch in ['z', 'z', 'z', 'z'] {
        ui.handle(UiEvent::Key(UiKey::Char(ch)), &ctx);
    }
    assert_eq!(ui.filtered_inventory_entries(&reg).len(), 0);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Down), &ctx), UiAction::None);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Up), &ctx), UiAction::None);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Enter), &ctx), UiAction::None);
    assert_eq!(
        ui.handle(UiEvent::Click { x: 640.0, y: 360.0 }, &ctx),
        UiAction::None
    );
    let mut cmds = Vec::new();
    ui.draw(&ctx, &mut cmds);
    assert_all_cmds_finite(&cmds);

    // Clear search and test scroll bounds on a compact viewport (320x240)
    // where total_rows > visible_rows.
    for _ in 0..10 {
        ui.handle(UiEvent::Key(UiKey::Backspace), &ctx);
    }
    assert_eq!(ui.inventory_search(), "");
    let small_ctx = UiCtx::new(320, 240, &reg, &tile_mapper);
    let small_layout = compute_inventory_layout(320, 240, all_entries.len(), 0);
    assert!(small_layout.max_scroll_row > 0);
    let scroll_steps = small_layout.max_scroll_row + 16;
    for _ in 0..scroll_steps {
        ui.handle(UiEvent::Key(UiKey::Down), &small_ctx);
    }
    assert_eq!(ui.inventory_scroll_row(), small_layout.max_scroll_row);
    for _ in 0..scroll_steps {
        ui.handle(UiEvent::Key(UiKey::Up), &small_ctx);
    }
    assert_eq!(ui.inventory_scroll_row(), 0);

    // Escape closes Inventory back to Screen::None.
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Escape), &ctx),
        UiAction::OpenScreen(Screen::None)
    );
    assert_eq!(ui.screen, Screen::None);
}

#[test]
fn settings_clamps_and_emits_actions() {
    let reg = Registry::builtin();
    let mut ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    ctx.settings = UiSettings {
        fov_deg: FOV_MIN,
        sensitivity: SENSITIVITY_MIN,
        day_length_ticks: DAY_LENGTH_PRESETS[0],
    };

    let mut ui = UiState::new();
    ui.open_screen(Screen::Settings);

    // FOV at min: Left clamps (None), Right steps by FOV_STEP.
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Left), &ctx), UiAction::None);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Right), &ctx),
        UiAction::SetFov(FOV_MIN + FOV_STEP)
    );
    ctx.settings.fov_deg = FOV_MAX;
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Right), &ctx), UiAction::None);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Left), &ctx),
        UiAction::SetFov(FOV_MAX - FOV_STEP)
    );

    // Sensitivity row.
    ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Left), &ctx), UiAction::None);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Right), &ctx),
        UiAction::SetSensitivity(SENSITIVITY_MIN + SENSITIVITY_STEP)
    );
    ctx.settings.sensitivity = SENSITIVITY_MAX;
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Right), &ctx), UiAction::None);

    // Day length row.
    ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Left), &ctx), UiAction::None);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Right), &ctx),
        UiAction::SetDayLength(DAY_LENGTH_PRESETS[1])
    );
    ctx.settings.day_length_ticks = DAY_LENGTH_PRESETS[DAY_LENGTH_PRESETS.len() - 1];
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Right), &ctx), UiAction::None);

    // Clicking '+' on FOV via shared layout works identically.
    ctx.settings.fov_deg = 75.0;
    let layout = compute_settings_layout(1280, 720);
    let (px, py) = layout.plus_buttons[0].center();
    assert_eq!(
        ui.handle(UiEvent::Click { x: px, y: py }, &ctx),
        UiAction::SetFov(80.0)
    );

    // Back row click returns to Pause.
    let (bx, by) = layout.rows[3].center();
    assert_eq!(
        ui.handle(UiEvent::Click { x: bx, y: by }, &ctx),
        UiAction::OpenScreen(Screen::Pause)
    );
    assert_eq!(ui.screen, Screen::Pause);
}

#[test]
fn death_respawn_and_help_navigation() {
    let reg = Registry::builtin();
    let ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    let mut ui = UiState::new();

    ui.open_screen(Screen::Death);
    // Escape cannot bypass Death screen.
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Escape), &ctx), UiAction::None);
    assert_eq!(ui.screen, Screen::Death);
    // Enter respawns.
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Enter), &ctx),
        UiAction::Respawn
    );
    assert_eq!(ui.screen, Screen::None);

    // Click Respawn button center.
    ui.open_screen(Screen::Death);
    let dlayout = compute_death_layout(1280, 720);
    let (rx, ry) = dlayout.respawn_button.center();
    assert_eq!(
        ui.handle(UiEvent::Click { x: rx, y: ry }, &ctx),
        UiAction::Respawn
    );
    assert_eq!(ui.screen, Screen::None);

    // Help screen draws all HELP_LINES and Back returns to Pause.
    ui.open_screen(Screen::Help);
    let mut cmds = Vec::new();
    ui.draw(&ctx, &mut cmds);
    let text_lines: Vec<&str> = cmds
        .iter()
        .filter_map(|c| match c {
            DrawCmd::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    for line in HELP_LINES {
        assert!(text_lines.contains(&line), "missing help line: {line}");
    }
    let hlayout = compute_help_layout(1280, 720);
    let (bx, by) = hlayout.back_button.center();
    assert_eq!(
        ui.handle(UiEvent::Click { x: bx, y: by }, &ctx),
        UiAction::OpenScreen(Screen::Pause)
    );
    assert_eq!(ui.screen, Screen::Pause);
}

#[test]
fn hud_hearts_20_13_1_0_playback_bar_recording_debug_command_toast() {
    let reg = Registry::builtin();
    let ui = UiState::new();

    // Exact half-heart mapping.
    assert_eq!(health_to_half_hearts(20.0), 20);
    assert_eq!(health_to_half_hearts(13.0), 13);
    assert_eq!(health_to_half_hearts(1.0), 1);
    assert_eq!(health_to_half_hearts(0.0), 0);
    assert_eq!(health_to_half_hearts(-5.0), 0);
    assert_eq!(health_to_half_hearts(f32::NAN), 0);

    // Verify exact heart rect counts (10 empty slots + full/half fills).
    let cases = [
        (20.0_f32, 10_usize, 0_usize),
        (13.0_f32, 6_usize, 1_usize),
        (1.0_f32, 0_usize, 1_usize),
        (0.0_f32, 0_usize, 0_usize),
    ];
    let hud_layout = compute_hud_layout(1280, 720);
    let full_inner_w = hud_layout.hearts[0].w - 4.0; // inset = 2.0 at scale 2.0
    for (hp, expected_full, expected_half) in cases {
        let mut ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
        ctx.health = hp;
        let mut cmds = Vec::new();
        ui.draw(&ctx, &mut cmds);

        // Only heart rects should be present when all optional HUD flags are off.
        assert_eq!(cmds.len(), HEART_COUNT + expected_full + expected_half);
        let mut full_count = 0usize;
        let mut half_count = 0usize;
        for cmd in &cmds {
            if let DrawCmd::Rect { w, color, .. } = cmd {
                if color[0] > 0.8 && color[1] < 0.2 {
                    if (*w - full_inner_w).abs() < 0.1 {
                        full_count += 1;
                    } else if (*w - full_inner_w * 0.5).abs() < 0.1 {
                        half_count += 1;
                    }
                }
            }
        }
        assert_eq!(full_count, expected_full, "health={hp}");
        assert_eq!(half_count, expected_half, "health={hp}");
    }

    // Playback fraction edge cases.
    assert_eq!(playback_fraction(0, 0), 0.0);
    assert_eq!(playback_fraction(0, 100), 0.0);
    assert!((playback_fraction(25, 100) - 0.25).abs() < 1e-6);
    assert_eq!(playback_fraction(150, 100), 1.0);

    // All HUD extras enabled simultaneously.
    let mut ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    ctx.health = 13.0;
    ctx.show_debug = true;
    ctx.fps = 60.0;
    ctx.position = [1.5, 64.0, -2.5];
    ctx.seed = 42;
    ctx.day_ticks = 6_000;
    ctx.recording = true;
    ctx.record_ticks = 321;
    ctx.playback = true;
    ctx.playback_tick = 250;
    ctx.playback_duration = 1_000;
    ctx.command_input = Some("/time set 0");
    ctx.toast = Some("Saved world");

    let mut cmds = Vec::new();
    ui.draw(&ctx, &mut cmds);
    assert_all_cmds_finite(&cmds);

    // Check playback progress fill rect width = 0.25 * track.w.
    let expected_fill_w = hud_layout.playback_track.w * 0.25;
    let has_playback_fill = cmds.iter().any(|c| match c {
        DrawCmd::Rect { x, y, w, h, color } => {
            (*x - hud_layout.playback_track.x).abs() < 0.01
                && (*y - hud_layout.playback_track.y).abs() < 0.01
                && (*w - expected_fill_w).abs() < 0.1
                && (*h - hud_layout.playback_track.h).abs() < 0.01
                && color[1] > 0.7
        }
        _ => false,
    });
    assert!(
        has_playback_fill,
        "expected 25% playback progress fill rect"
    );

    // Check recording dot + text, debug line, command prompt, and toast.
    let has_rec_dot = cmds.iter().any(|c| match c {
        DrawCmd::Rect { w, h, color, .. } => {
            (*w - *h).abs() < 0.01 && color[0] > 0.9 && color[1] < 0.2
        }
        _ => false,
    });
    assert!(has_rec_dot, "expected red recording dot");

    let texts: Vec<&str> = cmds
        .iter()
        .filter_map(|c| match c {
            DrawCmd::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(texts
        .iter()
        .any(|t| t.contains("FPS:60") && t.contains("Seed:42")));
    assert!(texts.contains(&"REC 321t"));
    assert!(texts.contains(&"PLAY 250/1000"));
    assert!(texts.contains(&"> /time set 0_"));
    assert!(texts.contains(&"Saved world"));
}

#[test]
fn draw_list_snapshot_counts_all_screens_at_1280x720() {
    let reg = Registry::builtin();
    let mut ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    ctx.show_debug = true;
    ctx.recording = true;
    ctx.playback = true;
    ctx.playback_tick = 50;
    ctx.playback_duration = 100;

    let screens = [
        (Screen::None, 20..=40, 0..=0, 3..=6),
        (Screen::Pause, 15..=30, 0..=0, 10..=10),
        (Screen::Inventory, 30..=140, 10..=120, 12..=15),
        (Screen::Settings, 18..=32, 0..=0, 11..=12),
        (Screen::Death, 6..=10, 0..=0, 2..=2),
        (Screen::Help, 10..=16, 0..=0, 14..=14),
    ];

    for (screen, rect_range, tile_range, text_range) in screens {
        let mut ui = UiState::new();
        ui.open_screen(screen);
        let mut cmds = Vec::new();
        ui.draw(&ctx, &mut cmds);
        assert_all_cmds_finite(&cmds);

        let rects = cmds
            .iter()
            .filter(|c| matches!(c, DrawCmd::Rect { .. }))
            .count();
        let tiles = cmds
            .iter()
            .filter(|c| matches!(c, DrawCmd::Tile { .. }))
            .count();
        let texts = cmds
            .iter()
            .filter(|c| matches!(c, DrawCmd::Text { .. }))
            .count();

        assert!(
            rect_range.contains(&rects),
            "{screen:?}: rects={rects} not in {rect_range:?}"
        );
        assert!(
            tile_range.contains(&tiles),
            "{screen:?}: tiles={tiles} not in {tile_range:?}"
        );
        assert!(
            text_range.contains(&texts),
            "{screen:?}: texts={texts} not in {text_range:?}"
        );

        let expanded = expand_text(&cmds);
        assert!(expanded.iter().all(|c| !matches!(c, DrawCmd::Text { .. })));
        assert_all_cmds_finite(&expanded);
    }
}

#[test]
fn no_panics_on_zero_tiny_and_8k_viewports() {
    let reg = Registry::builtin();
    let viewports = [(0, 0), (1, 1), (320, 240), (1280, 720), (7680, 4320)];
    let screens = [
        Screen::None,
        Screen::Pause,
        Screen::Inventory,
        Screen::Settings,
        Screen::Death,
        Screen::Help,
    ];

    for (vw, vh) in viewports {
        let mut ctx = UiCtx::new(vw, vh, &reg, &tile_mapper);
        ctx.show_debug = true;
        ctx.recording = true;
        ctx.playback = true;
        ctx.playback_tick = 10;
        ctx.playback_duration = 100;
        ctx.command_input = Some("/help");
        ctx.toast = Some("Viewport test");

        for screen in screens {
            let mut ui = UiState::new();
            ui.open_screen(screen);

            let mut cmds = Vec::new();
            ui.draw(&ctx, &mut cmds);
            if vw == 0 || vh == 0 {
                assert_eq!(cmds.len(), 0);
            } else {
                assert_ne!(cmds.len(), 0);
            }
            assert_all_cmds_finite(&cmds);

            let expanded = expand_text(&cmds);
            assert_all_cmds_finite(&expanded);

            // Feed pointer extremes and keys without panicking.
            let _ = ui.handle(
                UiEvent::MouseMove {
                    x: f32::NAN,
                    y: f32::INFINITY,
                },
                &ctx,
            );
            let _ = ui.handle(
                UiEvent::Click {
                    x: -10.0,
                    y: 99999.0,
                },
                &ctx,
            );
            let _ = ui.handle(UiEvent::Key(UiKey::Down), &ctx);
            let _ = ui.handle(UiEvent::Key(UiKey::Up), &ctx);
            let _ = ui.handle(UiEvent::Key(UiKey::Left), &ctx);
            let _ = ui.handle(UiEvent::Key(UiKey::Right), &ctx);
        }
    }
}

#[test]
fn inventory_tab_enables_digit_search_and_tile_closure_is_used() {
    let reg = Registry::builtin();
    let ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    let mut ui = UiState::new();
    ui.open_screen(Screen::Inventory);

    // Tab enables typing digits into search (e.g. searching "level_7").
    assert!(!ui.inventory_search_digits());
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Tab), &ctx), UiAction::None);
    assert!(ui.inventory_search_digits());
    for ch in ['l', 'e', 'v', 'e', 'l', '_', '7'] {
        assert_eq!(
            ui.handle(UiEvent::Key(UiKey::Char(ch)), &ctx),
            UiAction::None
        );
    }
    let filtered = ui.filtered_inventory_entries(&reg);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].1, "zc:water_level_7");

    // Draw emits a Tile with the exact tile_id from tile_mapper.
    let mut cmds = Vec::new();
    ui.draw(&ctx, &mut cmds);
    let tile_ids: Vec<u16> = cmds
        .iter()
        .filter_map(|c| match c {
            DrawCmd::Tile { tile_id, .. } => Some(*tile_id),
            _ => None,
        })
        .collect();
    assert_eq!(tile_ids, vec![tile_mapper(filtered[0].0)]);
}

#[test]
fn settings_non_finite_values_clamp_safely_without_panicking() {
    let reg = Registry::builtin();
    let mut ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    ctx.settings = UiSettings {
        fov_deg: f32::NAN,
        sensitivity: f32::INFINITY,
        day_length_ticks: 999_999,
    };
    let mut ui = UiState::new();
    ui.open_screen(Screen::Settings);

    // Stepping FOV from NaN uses clamped default (75.0) + 5.0 = 80.0.
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Right), &ctx),
        UiAction::SetFov(80.0)
    );
    // Stepping Sensitivity from +Inf uses clamped default (1.0) - 0.25 = 0.75.
    ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Left), &ctx),
        UiAction::SetSensitivity(0.75)
    );
    // Stepping DayLength left from > max preset snaps to largest preset < 999_999 (72_000).
    ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Left), &ctx),
        UiAction::SetDayLength(72_000)
    );
    let mut cmds = Vec::new();
    ui.draw(&ctx, &mut cmds);
    assert_all_cmds_finite(&cmds);
}

#[test]
fn expand_text_into_reuses_buffer_and_type_sizes_pinned() {
    use std::mem::size_of;
    assert_eq!(size_of::<Screen>(), 1);
    assert_eq!(size_of::<PauseItem>(), 1);
    assert_eq!(size_of::<LayoutRect>(), 16);
    assert_eq!(size_of::<UiSettings>(), 16);
    assert_eq!(size_of::<UiKey>(), 4);
    assert_eq!(size_of::<UiEvent>(), 12);
    assert_eq!(size_of::<UiAction>(), 16);

    let cmds = vec![DrawCmd::Text {
        x: 0.0,
        y: 0.0,
        scale: 1.0,
        text: "Reuse".to_string(),
        color: [1.0; 4],
    }];
    let mut buf = Vec::with_capacity(64);
    let cap_before = buf.capacity();
    expand_text_into(&cmds, &mut buf);
    assert_ne!(buf.len(), 0);
    assert_eq!(buf.capacity(), cap_before);
    let first_len = buf.len();
    buf.clear();
    expand_text_into(&cmds, &mut buf);
    assert_eq!(buf.len(), first_len);
    assert_eq!(buf.capacity(), cap_before);
}

#[test]
fn pause_focus_restores_subscreen_item_on_return() {
    // External review 2026-12-25: returning from Settings/Help reset
    // pause focus to Resume instead of the item that opened it.
    let reg = Registry::builtin();
    let ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    let mut ui = UiState::new();

    // Gameplay -> Pause starts on Resume.
    ui.handle(UiEvent::Key(UiKey::Escape), &ctx);
    assert_eq!(ui.screen, Screen::Pause);
    assert_eq!(ui.pause_selected(), 0);

    // Down x6 -> Settings, open it, Escape back: focus stays on Settings.
    for _ in 0..6 {
        ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    }
    assert_eq!(ui.pause_selected(), 6);
    ui.handle(UiEvent::Key(UiKey::Enter), &ctx);
    assert_eq!(ui.screen, Screen::Settings);
    ui.handle(UiEvent::Key(UiKey::Escape), &ctx);
    assert_eq!(ui.screen, Screen::Pause);
    assert_eq!(ui.pause_selected(), 6);

    // Down -> Help, open, Escape back: focus stays on Help.
    ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    assert_eq!(ui.pause_selected(), 7);
    ui.handle(UiEvent::Key(UiKey::Enter), &ctx);
    assert_eq!(ui.screen, Screen::Help);
    ui.handle(UiEvent::Key(UiKey::Escape), &ctx);
    assert_eq!(ui.screen, Screen::Pause);
    assert_eq!(ui.pause_selected(), 7);
}
