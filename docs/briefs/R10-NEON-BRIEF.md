# R10 Brief: `zc-ui` — menus, inventory, settings, HUD text (pure logic)

You are Neon. Build NEW crate `crates/zc-ui` from guides
(registry/render/sim + architecture). Pure UI logic + draw list;
NO window/GPU/input deps. Viewer (Muse) feeds events and renders
the draw list as solid-colour quads + atlas tile quads.

## Pinned v1 design

- Draw list: `DrawCmd::Rect {x,y,w,h,color:[f32;4]}`,
  `DrawCmd::Tile {x,y,size,tile_id:u16}`,
  `DrawCmd::Text {x,y,scale,text:String,color}` — but text must
  ALSO be expandable in-crate: `expand_text(cmds) -> Vec<Rect>`
  using embedded 5x7 bitmap font (ASCII 32..=126, uppercase+
  lowercase+digits+punct; unknown char = '?'), run-merged
  horizontal pixel runs so a line is tens of rects not thousands.
  `text_width(text, scale) -> f32` exact.
- Screens state machine: `UiState { screen: Screen }`,
  Screen = None | Pause | Inventory | Settings | Death | Help.
  Events: `UiEvent::Key(UiKey)` (Up/Down/Left/Right/Enter/Escape/
  Tab/Char(char)/Backspace), `UiEvent::Click{x,y}`,
  `UiEvent::MouseMove{x,y}`. Output `UiAction` enum:
  None, Resume, Save, Load, ToggleRecord, TogglePlayback, Quit,
  Respawn, PickBlock{state:BlockStateId}, SetFov(f32),
  SetSensitivity(f32), SetDayLength(u64), OpenScreen(Screen).
  `handle(event, ctx) -> UiAction`; `draw(ctx, out: &mut Vec<DrawCmd>)`.
  Ctx: viewport w/h, registry (for inventory entries: id,key,
  tile via caller-supplied `&dyn Fn(BlockStateId)->u16`), hotbar
  [BlockStateId;9], selected_slot, health f32, settings values,
  recording/playback flags, fps, position, seed, day_ticks,
  command_input Option<&str>, toast Option<&str>.
- Pause menu: Resume, Save (F5), Load (F9), Record on/off,
  Playback, Inventory, Settings, Help, Quit. Keyboard + mouse
  hover/click, highlighted selection, dim background.
- Inventory (creative palette): grid of ALL registry states
  (skip air), tile icon + key label on hover/selected, search
  filter by typed text (substring on key), arrows navigate,
  Enter/click picks into selected hotbar slot (PickBlock),
  number keys 1-9 choose target slot, Esc closes. Scroll when
  grid exceeds viewport (page by rows, deterministic layout
  function shared by draw + click hit-testing — single source).
- Settings: FOV 60..=110 step 5, sensitivity 0.5x..=2x step
  0.25, day length (ticks) presets; Left/Right adjust, actions
  emitted on change; values clamped.
- Death screen: "You died", Respawn button/Enter.
- Help screen: controls list (static text lines).
- HUD extras in draw when screen==None: hearts row from health
  (10 hearts, half-heart), FPS/position/seed debug line
  (toggleable flag in ctx), recording indicator (red dot +
  tick count), playback bar (progress fraction + tick/duration),
  command input line with prompt, toast line. Crosshair/hotbar
  already exist in renderer — do NOT redraw them.
- Layout deterministic pure functions; hit-testing uses same
  rects as draw (test: click centre of each pause item yields
  its action; inventory click yields that cell's state).
- Deps: zc-registry only. Zero external. Edition 2021, forbid
  unsafe, English. Guide mandatory format.

## Tests required

Font: width, unknown char, run-merge count bound, expand
determinism. Pause: keyboard wrap navigation, click actions,
hover. Inventory: filter narrows, pick correct state, slot
keys, scroll bounds, empty filter result safe. Settings clamps
+ actions. Death respawn. HUD: hearts for 20/13/1/0 health,
playback bar fraction, recording indicator. Draw-list snapshot
counts for each screen at 1280x720 (assert ranges + key rects).
No panics on tiny viewport (320x240, 0x0) and huge (8K).

## Deliverable

ONE zip `zacraftntion-r10-ui.zip`: `crates/zc-ui`,
`docs/guides/zc-ui.md`, design note, `R10-REPORT.md` (screens,
actions, font, layout rules, exact fmt/clippy/test, deferred,
zip size + SHA-256 from actual file). Delete target/.
