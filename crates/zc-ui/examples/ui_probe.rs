//! Hands-on probe for `zc-ui`: drive the pure state machine through
//! pause -> settings -> back (focus restore), inventory search, HUD
//! draw-command counts per screen, and the 5x7 font metrics.
//!
//! Run: `cargo run -p zc-ui --example ui_probe`

#![forbid(unsafe_code)]

use zc_registry::{BlockStateId, Registry};
use zc_ui::{health_to_half_hearts, text_width, DrawCmd, Screen, UiCtx, UiEvent, UiKey, UiState};

fn main() {
    let reg = Registry::builtin();
    let tile = |id: BlockStateId| id.get();
    let ctx = UiCtx::new(1280, 720, &reg, &tile);
    let mut ui = UiState::new();
    let mut cmds: Vec<DrawCmd> = Vec::new();

    println!("== zc-ui probe (1280x720) ==");
    for screen in [
        Screen::None,
        Screen::Pause,
        Screen::Inventory,
        Screen::Settings,
        Screen::Help,
        Screen::Death,
    ] {
        ui.open_screen(screen);
        cmds.clear();
        ui.draw(&ctx, &mut cmds);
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
        println!(
            "{screen:?} draw cmds={} rects={rects} tiles={tiles} texts={texts}",
            cmds.len()
        );
    }

    // Pause focus restore: Settings -> back keeps focus on Settings.
    ui.open_screen(Screen::None);
    ui.handle(UiEvent::Key(UiKey::Escape), &ctx);
    for _ in 0..6 {
        ui.handle(UiEvent::Key(UiKey::Down), &ctx);
    }
    ui.handle(UiEvent::Key(UiKey::Enter), &ctx);
    println!("\npause -> down x6 -> enter: screen={:?}", ui.screen);
    ui.handle(UiEvent::Key(UiKey::Escape), &ctx);
    println!(
        "settings -> escape: screen={:?} pause focus index={} (6=Settings, restored)",
        ui.screen,
        ui.pause_selected()
    );

    // Inventory search narrows the 123-entry grid.
    ui.open_screen(Screen::Inventory);
    let all = ui.filtered_inventory_entries(&reg).len();
    for ch in "redstone".chars() {
        ui.handle(UiEvent::Key(UiKey::Char(ch)), &ctx);
    }
    let filtered = ui.filtered_inventory_entries(&reg);
    println!(
        "\ninventory: {all} entries, search {:?} -> {} entries (first: {})",
        ui.inventory_search(),
        filtered.len(),
        filtered.first().map_or("-", |&(_, key)| key)
    );

    println!(
        "\nfont: text_width(\"ZaCraftntion\", 2.0) = {} px; half-hearts: 20hp={} 7hp={} 0.1hp={}",
        text_width("ZaCraftntion", 2.0),
        health_to_half_hearts(20.0),
        health_to_half_hearts(7.0),
        health_to_half_hearts(0.1)
    );
}
