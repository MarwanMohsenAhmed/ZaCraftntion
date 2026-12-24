# R10 Design Note: `zc-ui`

## 1. Goal & Scope Boundary

`zc-ui` provides pure-logic menus, creative inventory, settings, death/help screens, HUD extras, and an embedded 5×7 bitmap font that expands into solid-colour rectangles. It depends **only** on `zc-registry` and `std` so it compiles headless, runs deterministic unit/integration tests without a GPU or window, and stays `wasm32`-ready.

The host viewer (`zc-render` / `zc-game`) owns:
- OS windowing, cursor lock, and translating `winit` events into `UiEvent`.
- Rendering the resulting `DrawCmd::Rect` and `DrawCmd::Tile` quads in a 2D overlay pass.
- Rendering the crosshair and hotbar (already implemented in the viewer; `zc-ui` deliberately does not redraw them).

## 2. Key Design Decisions & Alternatives Considered

### A. `expand_text(cmds: &[DrawCmd]) -> Vec<DrawCmd>` vs. dropping `Tile` commands
- **Decision:** `expand_text` (and reusable-buffer `expand_text_into`) takes `&[DrawCmd]` and emits `Vec<DrawCmd>` containing only `DrawCmd::Rect` and `DrawCmd::Tile` (zero `DrawCmd::Text`), preserving exact painter's order.
- **Why:** On `Screen::Inventory`, background panels (`Rect`), block icons (`Tile`), selection borders (`Rect`), and footer/slot labels (`Text`) are interleaved in z-order. Returning `Vec<DrawCmd>` lets the renderer iterate one flat painter-ordered stream of solid quads + atlas tile quads without splitting layers or losing z-order.

### B. Horizontal Run-Merging in the 5×7 Font
- **Decision:** Each glyph is 5×7 (`[u8; 7]`, bits `4..=0` left-to-right), with `advance = 6` (1 px inter-glyph gap). `rasterize_text` scans each row and merges consecutive `1`-bits into a single `DrawCmd::Rect`.
- **Why:** Because there is a 1 px blank gap between glyphs, horizontal runs never cross glyph boundaries, keeping the algorithm O(chars × 35) with zero scratch allocation. A 25-character debug line emits ~100–150 quads instead of ~350–400 naive pixel quads, and solid bars like `"-----"` emit 1 quad per glyph. Vertical run-merging was considered and rejected as unnecessary complexity for a 5×7 bitmap font.

### C. Single-Source-of-Truth Layout Functions
- **Decision:** Every screen has a pure `compute_*_layout(vw, vh, ...) -> *Layout` function returning exact `LayoutRect` structs. Both `UiState::draw` and `UiState::handle(Click | MouseMove)` invoke the same function.
- **Why:** Eliminates hit-test/render drift by construction. Tests can directly assert that clicking `layout.items[i].center()` yields the exact action for item `i`, and clicking `layout.cell_rect_for_index(k).center()` yields `PickBlock { state: entries[k].0 }`.
- **Safety:** All dynamic upper-bound clamps use `safe_clamp(val, lo, hi)` so degenerate viewports (`0×0`, `1×1`) never trigger Rust's `f32::clamp` `min > max` panic.

### D. Inventory Number Keys (`1..=9`) vs. Digit Search
- **Decision:** In `Screen::Inventory`, `'1'..='9'` selects hotbar target slot `0..=8` and emits `UiAction::SelectSlot(slot)` by default, while letters and punctuation (`a-z`, `_`, `:`, `-`, `0`) filter the search box immediately. Pressing `Tab` toggles `inventory_search_digits` so users can also search numbered registry states like `zc:water_level_7` or `zc:redstone_wire_15`.
- **Why:** Satisfies both immediate creative-palette hotbar slot selection (`1..=9`) and full searchability of numbered block states in `zc-registry` without requiring a separate focus-click step.

### E. `UiAction::SelectSlot(u8)` Addition
- **Decision:** Added `UiAction::SelectSlot(u8)` alongside the 13 brief-specified `UiAction` variants while keeping `UiAction::PickBlock { state: BlockStateId }` with its exact signature.
- **Why:** Because `UiCtx` borrows the host's `selected_slot`, returning `SelectSlot(slot)` lets the host immediately sync `PlayerState::selected_slot` when the user presses `1..=9` or clicks a target slot in Inventory, while `UiState::inventory_target_slot(&ctx)` also tracks it locally.

## 3. Integration Seam with `zc-render` & `zc-sim`
1. **Tile mapping:** `UiCtx::tile_for_state: &'a dyn Fn(BlockStateId) -> u16` decouples `zc-ui` from `zc-meshing` and `zc-render`. The viewer passes its existing state→tile lookup closure.
2. **Settings mapping:** `SetFov(deg)` maps to `Camera::fov_y = deg.to_radians()`; `SetSensitivity(mult)` scales mouse look deltas; `SetDayLength(ticks)` configures the viewer's day/night cycle period.
3. **HUD non-duplication:** `Screen::None` draws hearts (leaving a `36 * scale` px bottom band for the viewer's hotbar), debug line, recording badge, playback bar, command prompt, and toast banner—never crosshair or hotbar.
