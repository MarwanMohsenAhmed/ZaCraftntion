# Piston — deep analysis

Block: `minecraft:piston`. ZaCraftntion: **already largely
implemented, not absent** — 12 base states, item, drop,
placement, and a working push engine exist, shared with the
sticky sibling analysed in `sticky_piston.md` (read that first;
this file covers only the **non-sticky deltas** plus an audit
of the shared machinery, and does not repeat shared spec).
Analysis only: no code or BLOCK-LIST change, no `--` claimed.
Exact parity needs **0 new base states / 0 new items / 2 new
tiles** for this block itself (`piston_bottom`, `piston_inner`;
`piston_top`/`piston_side` already in the atlas — the family's
third missing tile, `piston_top_sticky`, is counted under
sticky), plus shared-system work (head `type`, `moving_piston`,
quasi-connectivity, adhesion) counted under those
blocks/systems, not here. Faithful tiles verified in both
local clones (`~/workspace/faithful-ref/{f32,f64}`):
`piston_top.png`, `piston_side.png`, `piston_bottom.png`,
`piston_inner.png` — f32 all 32×32, f64 all 64×64, single
frame each, none an animated strip, no cropping needed.

Target edition: **Java Edition** (Bedrock differs: no
quasi-connectivity, waterloggable, movable block entities,
different short-pulse behaviour — none of that is to clone).

## 1. Minecraft spec — deltas vs sticky (shared spec in sticky_piston.md §1)

- **Identity**: the plain piston **pushes only**. On
  retraction the head withdraws and whatever it pushed stays
  where it was pushed — there is no pull of the block touching
  the head, ever. This single difference is the whole block;
  everything else (states, powering, timing, classification)
  is shared machinery.
- **12 states**: `facing` (up/down/north/south/east/west) ×
  `extended` (bool), default `facing=north, extended=false`
  `[verify default]`. No waterlogged state in Java. Its head
  is `piston_head` with `type=normal` (sticky uses
  `type=sticky`); `moving_piston` is the technical
  block-entity block during the 2-game-tick motion.
- **Static row**: hardness **1.5**, blast resistance **1.5**,
  stack 64, emission 0, not flammable, does not catch fire
  from lava `[verify]`, not waterloggable (Java) — identical
  row to sticky.
- **Tool/harvest**: `mineable/pickaxe` for speed in Java, but
  **no harvest gate** — any tool/hand breaks it and it always
  drops itself. Breaking an extended base drops the piston
  and the head vanishes; breaking the head alone drops
  nothing `[verify]`. Fortune/Silk Touch irrelevant.
- **Shape**: retracted = full cube, opaque. Extended base is
  shortened along facing (12/16 deep `[verify]`) with
  directional opacity; the head is a thin plate plus arm in
  the front cell. Not a redstone conductor `[verify
  sturdy-face/support and spawn rules per face]`.
- **Placement**: **always facing toward the player**
  (dominant look axis, inverted): look down → faces up, look
  north → faces south. Placed retracted; if already powered
  it then extends via block update. Cannot be placed extended.
- **Powering**: powered from any side **except through the
  head/face side**. **Quasi-connectivity** (Java): also
  powered if the block *above* it would be powered, but it
  only reacts when it receives a block update (BUD
  behaviour) — the classic clone trap in both directions.
- **Extension**: finishes in **2 game ticks** via
  `moving_piston`; pushes at most **12** blocks,
  all-or-nothing (13th movable block or any immovable → does
  not fire, no partial push). Entities in the path are
  pushed; if they cannot move, blocks can suffocate them.
  Extend/contract sounds audible in a 31×31×31 cube `[verify
  exact sound ids]`.
- **Retraction / clone traps vs sticky**: starts immediately
  on depower (Java), finishes 2 game ticks later, and pulls
  **nothing** — the pushed block is left behind by design.
  **Short-pulse trap, inverted vs sticky**: a 1–2 game-tick
  pulse `[verify exact threshold]` makes a normal piston
  extend and retract leaving its block pushed out (this is
  how block-dropping / single-block movers work), whereas
  the same pulse on sticky *fails to pull back* — do not
  implement one pulse rule and share it; the observable
  difference is precisely pull-vs-no-pull, and a naive
  "retract = undo extend" engine would break both. A second
  trap: because it never pulls, `PushOnly` classification
  (glazed terracotta etc.) is irrelevant to this block's
  retraction — it only matters to sticky — but push-side
  classification is fully shared.
- **Push classification**: most blocks movable; immovable
  includes bedrock, obsidian-class `PushReaction::Block`,
  extended pistons/heads, and in Java **all block-entity
  blocks** (chest, furnace, hopper…); destroy-reaction blocks
  (torch, wire, plants…) break and **drop their item** when
  pushed into, and do not count toward 12 `[verify per-block
  table]`. Cannot push into the void or past build height.
  Slime/honey adhesion (branching drag, ≤12 total, slime and
  honey don't stick to each other) applies to pushes from
  this block exactly as from sticky; owner deferred that
  physics (2026-12-26: «لا كمل بعدين») — registration first.
- **Recipe**: shaped 3×3 — top row 3× any `#minecraft:planks`,
  middle row cobblestone / iron ingot / cobblestone, bottom
  row cobblestone / redstone dust / cobblestone (4
  cobblestone total) → 1 piston `[verify layout]`. Unlike
  sticky, every ingredient already exists in ZaCraftntion
  (planks tag group, cobblestone, `zc:iron_ingot`,
  `zc:redstone`), so this recipe is unblocked today; it is
  also the prerequisite ingredient for the sticky recipe
  (shapeless slimeball + piston). No reverse recipe; not
  smeltable/traded `[verify trades]`.
- **Map colour / sound**: map colour `[verify]` (do not clone
  the current default 0); block sound type wood-class
  `[verify]` plus dedicated extend/contract sounds.
  Note-block instrument `[verify]`.
- **Identity consumers/negatives**: observer/comparator do
  not read it specially `[verify]`; not a conductor, not a
  beacon base, not fuel/compostable; a retracted piston is
  itself movable by another piston (keeps facing, stays
  non-sticky), an extended one is immovable; redstone dust
  support on its faces follows sturdy-face rules `[verify]`.

## 2. Current ZaCraftntion state (grep-verified; shared-machinery audit)

- **States/row**: 12 normal base states exist
  (`zc:piston_{facing}` ids 58..=63 retracted, 64..=69
  extended, inside the shared layout in
  `crates/zc-registry/src/builtin.rs`:
  `piston_state(sticky, extended, facing)`, helpers
  `is_piston_base/piston_is_sticky/piston_is_extended/
  piston_facing`), all `opaque_cube(..., 1.5,
  ToolTag::Pickaxe)` with blast 1.5 and drop `zc:piston` set
  in `apply_minecraft_props`; `requires_correct_tool` stays
  false — hardness/blast/tool/no-gate/drop already match.
  Head: 6 shared `zc:piston_head_{facing}` states (82..=87),
  drop `None`; **no `type=normal/sticky`, no `short`, no
  `moving_piston`** anywhere in `crates/` — so a normal and a
  sticky head are currently the same block, and stickiness
  lives only on the base (correct for retraction logic,
  wrong for head identity/tiles).
- **Item**: `zc:piston` block item exists
  (`crates/zc-items/src/lib.rs`, bound to
  `PISTON_BASE_FIRST` = facing-up retracted; placement
  reorients, so the default facing is cosmetic `[verify stack
  64]`). **No recipe** produces it (`grep 'result:
  "zc:piston"'` = 0) even though all four ingredients and the
  `#planks` tag group already exist — Survival-unobtainable
  for no structural reason. This also blocks sticky's recipe
  chain.
- **Engine** (`crates/zc-behavior/src/piston.rs`, 353 lines,
  shared): `step_piston` extends when powered/retracted,
  retracts when depowered/extended; `PISTON_PUSH_LIMIT = 12`,
  all-or-nothing scan, farthest-first commit, head
  placed/removed, neighbour wakeups, self-repower
  rescheduling, chunk-border atomicity. The non-sticky delta
  is correctly implemented: `retract` pulls only `if sticky`,
  otherwise the head cell becomes air and the pushed block
  stays — no-pull parity holds in the instant-edit model.
  Classification is data-driven via `PushReaction`
  (Destroy→poppable, Block→immovable, Normal/PushOnly→movable)
  plus special cases (primed TNT, head, command block,
  extended base immovable; fluids/wire/torches/lever
  poppable). Tests exist (`tnt_piston_tests.rs`:
  `piston_push_1_and_12_blocks_and_fail_on_13_or_immovable`,
  `piston_retract_normal_leaves_block_sticky_pulls_and_skips_obsidian`,
  `piston_strong_solid_power_depower_retract_and_head_cell_no_self_power`;
  `roast_r6_regressions.rs`: retract aborts on unloaded head
  chunk, does not destroy a foreign head;
  `command_block_tests.rs`: immovability both ways).
- **Placement** (`crates/zc-sim/src/interaction.rs`):
  retracted, stickiness preserved — but facing is
  `facing_from_look(look)`, i.e. **the way the player looks,
  exactly opposite** to Minecraft's toward-the-player rule.
  Live bug for both piston kinds, not a missing feature.
  Breaking an extended base has **no head cleanup** in
  `zc-sim` (grep: piston appears only in placement) — the
  head is orphaned where Minecraft removes it `[verify
  in-game]`.
- **Powering**: `is_piston_powered` checks adjacent sources/
  wire/strongly-powered solids, ignoring the head cell —
  correct as far as it goes, but **no quasi-connectivity/BUD**
  (grep `quasi` in `crates/` empty): power that would feed
  the cell above is invisible.
- **Timing/entities**: extension/retraction are **instant**
  single-step edits — no 2-tick motion, no `moving_piston`,
  no short-pulse behaviour (for this block: no
  extend-and-leave timing distinction to get wrong yet, but
  also no 1-tick-pulse block-dropping), no entity pushing/
  suffocation, no extend/contract sounds.
- **Adhesion**: slime/honey rows+tiles+items exist, but the
  engine is purely linear — pushing slime/honey drags
  nothing adjacent. (Owner-deferred system, see §1.)
- **Classification bugs (shared)**: `PushOnly` treated as
  fully Movable (harmless for this block's push, wrong for
  sticky's pull); Destroy-reaction blocks pop to air
  **without drops** (code comment says so; the
  `PushReaction::Destroy` doc itself says "destroyed
  (drops)") — this one *does* hit normal-piston pushes.
  Block-entity immovability relies on each row's push flag —
  no systematic guarantee `[verify chest/furnace-class rows]`.
- **Tiles/shape**: meshing gives every base the `PISTON_TOP`
  tile (34/35/36 = side/top/head in
  `crates/zc-meshing/src/tiles.rs`) on the facing face —
  correct tile for this block, wrong for sticky — and
  `PISTON_SIDE` on all other faces (no `piston_bottom` back,
  no `piston_inner` extended sides); head is one tile on all
  faces. Resource pack lists only
  `piston_side/piston_top/piston_head`. Extended base and
  head are full opaque cubes (opacity 15,
  `BlockShape::FullCube`) — no shortened base, plate/arm
  head, or directional opacity; map colour is the default 0
  and sound the default Stone, both wrong/unverified.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/drop | 12 + item, self-drop, no gate | all present, 1.5/1.5 pickaxe | — |
| No-pull retraction | pushed block stays | implemented + tested | — |
| Placement facing | toward player | look direction (inverted) | **bug** |
| Push core | ≤12, all-or-nothing | implemented + tested | — |
| Quasi-connectivity | Java BUD behaviour | absent | system |
| Timing | 2gt moving, short-pulse drop | instant edits | system |
| Head/moving blocks | type normal/sticky, moving_piston | 6 shared heads, no moving | shared |
| Break extended base | head vanishes | head orphaned `[verify]` | **bug** |
| Slime/honey adhesion | branching drag, ≤12 | linear only (deferred) | system |
| Entities | pushed/suffocated | untouched | system |
| Destroy drops | item drops | pops, no drop | **bug** |
| Tiles | top, side, bottom, inner | top+side only | 2 tiles |
| Shape/opacity | shortened base, plate head | full opaque cubes | shape wave |
| Map/sound | `[verify]` / wood+extend sounds | 0 / Stone default | row data |
| Recipe | planks/cobble/iron/redstone 3×3 | none, ingredients all exist | Survival source |

## 4. Plan (dependency-ordered; registration first, systems later)

1. **XS fixes, no allocation**: invert piston placement
   facing (toward player, both kinds; pin 6 look directions
   in tests); remove the head when an extended base is
   broken; make Destroy-reaction pops spawn the block's
   drop. (The `PushOnly` pull split is sticky's fix, shared
   code.) Owner: `zc-sim` + `zc-behavior`.
2. **Recipe (unblocked now)**: shaped 3×3 piston recipe from
   existing `#planks` tag + cobblestone + iron ingot +
   redstone — lands before sticky's, which additionally
   needs a slimeball item. Owner: `zc-items`.
3. **Tiles (2 new, counts only)**: `piston_bottom` for the
   back face, `piston_inner` for extended-base sides; head
   faces split (plate top normal/sticky, arm sides) once
   head type exists. Faithful f32/f64 verified single-frame.
   Owner: `zc-meshing` + `zc-render` resource-pack list, in
   lockstep.
4. **Row data**: map colour + wood sound group once
   `[verify]` values are dump-checked; pin
   blast/hardness/no-gate tests.
5. **Shape wave (shared)**: extended-base shortened extents
   + head plate/arm in meshing and physics tables together,
   directional opacity.
6. **Systems later (owner-deferred)**: quasi-connectivity/
   BUD power check, 2-tick `moving_piston` + short-pulse
   block-dropping (normal leaves, sticky fails to pull —
   keep the asymmetry), head `type`, slime/honey adhesion
   branching, entity push/suffocate, extend/contract sounds.
   Architecture note: the current instant-edit engine has no
   block-event/moving-block-entity concept, so timing parity
   is a redesign of `step_piston` into scheduled block
   events, not a tweak — do not fake it with delayed
   whole-step retries.

## 5. Owner questions

- Fix placement inversion now (changes muscle memory of
  existing worlds/builds) or bundle with the tile wave?
  (Same question as sticky — one fix covers both.)
- `--` criteria: recommended held until placement + tiles +
  recipe land and quasi-connectivity/timing are decided;
  adhesion stays deferred per «لا كمل بعدين» and should not
  block `--` if the owner agrees it is system scope.
