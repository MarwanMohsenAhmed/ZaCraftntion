//! Wave 3 container grid UI overlay tests.

use zc_registry::{BlockStateId, Registry};
use zc_ui::{DrawCmd, Screen, UiAction, UiCtx, UiEvent, UiKey, UiState};

fn tile_mapper(_state: BlockStateId) -> u16 {
    0
}

#[test]
fn container_screen_navigation_draw_and_close() {
    let reg = Registry::builtin();
    let ctx = UiCtx::new(1280, 720, &reg, &tile_mapper);
    let mut ui = UiState::new();

    let mut slots = vec![None; 27];
    slots[0] = Some(("zc:diamond".to_string(), 12));
    slots[9] = Some(("zc:iron_ingot".to_string(), 32));
    ui.open_container("Chest", slots);
    assert_eq!(ui.screen, Screen::Container);
    assert_eq!(ui.container_selected(), 0);

    // Arrow navigation moves across the 9x3 grid.
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Right), &ctx), UiAction::None);
    assert_eq!(ui.container_selected(), 1);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Down), &ctx), UiAction::None);
    assert_eq!(ui.container_selected(), 10);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Up), &ctx), UiAction::None);
    assert_eq!(ui.container_selected(), 1);
    assert_eq!(ui.handle(UiEvent::Key(UiKey::Left), &ctx), UiAction::None);
    assert_eq!(ui.container_selected(), 0);

    // Draw emits panel, 27 slot rects, and text commands.
    let mut cmds = Vec::new();
    ui.draw(&ctx, &mut cmds);
    let rect_count = cmds
        .iter()
        .filter(|c| matches!(c, DrawCmd::Rect { .. }))
        .count();
    assert!(rect_count >= 29);

    // Escape closes the container overlay back to Screen::None.
    assert_eq!(
        ui.handle(UiEvent::Key(UiKey::Escape), &ctx),
        UiAction::OpenScreen(Screen::None)
    );
    assert_eq!(ui.screen, Screen::None);
}
