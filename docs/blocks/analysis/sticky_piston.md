# Sticky Piston — deep analysis

Block: `minecraft:sticky_piston`. ZaCraftntion: **already largely
implemented, not absent** — 12 base states, item, drop, placement,
and a working push/pull engine exist; the gaps are placement
direction, tiles/shape, quasi-connectivity, timing/moving blocks,
slime/honey adhesion, entities, and crafting. Analysis only: no
code or BLOCK-LIST change, no `--` claimed. Exact parity needs
**0 new base states / 0 new items / 3 new tiles** for this block
itself (`piston_top_sticky`, `piston_bottom`, `piston_inner`),
plus shared-system work (head `type`, `moving_piston`, adhesion)
counted under those blocks/systems, not here. Faithful tiles
verified in both local clones: `piston_top_sticky.png`,
`piston_top.png`, `piston_side.png`, `piston_bottom.png`,
`piston_inner.png` — f32 all 32×32, f64 all 64×64, single frame
each, none an animated strip, no cropping needed.

Target edition: **Java Edition** (Bedrock differs: no
quasi-connectivity, waterloggable, movable block entities,
different short-pulse behaviour — none of that is to clone).

## 1. Minecraft spec (Wiki semantics; uncertain values `[verify]`)

- **Identity**: piston variant that pushes like a normal piston
  and additionally **pulls the one block touching its head**
  back on retraction. Only that block returns; blocks pushed
  beyond it stay. It sticks only at the retract moment — it
  does not hold blocks against gravity or sideways pushes.
- **12 states**: `facing` (up/down/north/south/east/west) ×
  `extended` (bool), default `facing=north, extended=false`
  `[verify default]`. No waterlogged state in Java. The head
  is a separate block (`piston_head`, `facing` × `type=normal/
  sticky` × `short` `[verify]`); `moving_piston` is the
  technical block-entity block during the 2-game-tick motion.
- **Static row**: hardness **1.5**, blast resistance **1.5**,
  stack 64, emission 0, not flammable, does not catch fire
  from lava `[verify]`, not waterloggable (Java).
- **Tool/harvest**: `mineable/pickaxe` for speed in Java, but
  **no harvest gate** — any tool/hand breaks it and it always
  drops itself (sticky form, never a plain piston + slimeball).
  Breaking an extended base drops the sticky piston and the
  head vanishes; breaking the head alone drops nothing
  `[verify]`. Fortune/Silk Touch irrelevant.
- **Shape**: retracted = full cube, opaque. Extended base is
  shortened along facing (12/16 deep `[verify]`) with
  directional opacity (light passes only through certain
  faces); the head is a thin plate plus arm in the front cell.
  Neither extended part is a full opaque cube; the piston is
  not a redstone conductor `[verify sturdy-face/support and
  spawn rules per face]`.
- **Placement**: **always facing toward the player** (dominant
  look axis, inverted): look down → faces up, look north →
  faces south. Placed retracted; if already powered it then
  extends via block update. Cannot be placed extended.
- **Powering**: powered from any side **except through the
  head/face side**: adjacent source, wire pointing in, powered
  conductor adjacent, torch adjacent. **Quasi-connectivity**
  (Java): also powered if the block *above* it would be
  powered, but it only reacts when it receives a block update
  (BUD behaviour) — the classic clone trap in both directions.
- **Extension**: finishes in **2 game ticks** via
  `moving_piston`; pushes at most **12** blocks, all-or-nothing
  (13th movable block or any immovable → does not fire, no
  partial push). Entities in the path are pushed; if they
  cannot move, blocks can suffocate them. Extend/contract
  sounds audible in a 31×31×31 cube `[verify exact sound ids]`.
- **Retraction**: starts immediately on depower (Java),
  finishes 2 game ticks later; sticky pulls the single
  movable block at head+1 into the head cell. Immovable/
  push-only block there is simply left behind. **Short-pulse
  trap**: a pulse shorter than 3 game ticks can make it push
  its block out and fail to pull it back (block dropping).
- **Push/pull classification**: most blocks movable; immovable
  includes bedrock, obsidian-class `PushReaction::Block`,
  extended pistons/heads, and in Java **all block-entity
  blocks** (chest, furnace, hopper…); push-only (glazed
  terracotta, heavy-core-on-Bedrock style rows) moves when
  pushed but is **never pulled**; destroy-reaction blocks
  (torch, wire, plants…) break and **drop their item** when
  pushed into, and do not count toward 12 `[verify per-block
  table]`. Cannot push into the void or past build height.
- **Slime/honey adhesion**: pushing/pulling a slime or honey
  block drags movable blocks adjacent to it (branching, still
  ≤12 total); slime and honey do not stick to *each other*;
  entities on/against moving slime bounce / honey carries
  `[verify entity details]`. Owner deferred this physics
  (2026-12-26: «لا كمل بعدين») — registration first.
- **Recipe**: shapeless slimeball + piston → 1 sticky piston
  (2×2 grid legal). Piston itself: 3 planks / 4 cobblestone /
  iron ingot / redstone dust, shaped 3×3 `[verify layout]`.
  No reverse recipe; not smeltable/traded `[verify trades]`.
- **Map colour / sound**: map colour `[verify]` (do not clone
  the current default 0); block sound type wood-class
  `[verify]` plus dedicated extend/contract sounds. Note-block
  instrument `[verify]`.
- **Identity consumers/negatives**: observer/comparator do not
  read it specially `[verify]`; it is not a conductor, not a
  beacon base, not fuel/compostable; a retracted sticky piston
  is itself movable by another piston (keeps facing/stickiness),
  an extended one is immovable; redstone dust support on its
  faces follows sturdy-face rules `[verify]`, and support-
  requiring blocks are only safe on its back in Java.

## 2. Current ZaCraftntion state (grep-verified)

- **States/row**: 12 sticky base states exist
  (`zc:sticky_piston_{facing}` + `_extended_` forms) inside the
  shared piston layout in `crates/zc-registry/src/builtin.rs`
  (`piston_state(sticky, extended, facing)`, helpers
  `is_piston_base/piston_is_sticky/piston_is_extended/
  piston_facing`), all `opaque_cube(..., 1.5, ToolTag::Pickaxe)`
  with blast 1.5 and drop `zc:sticky_piston` set in
  `apply_minecraft_props`; `requires_correct_tool` stays false
  — hardness/blast/tool/no-gate/drop already match. Head: 6
  shared `zc:piston_head_{facing}` states, drop `None`; **no
  sticky head type, no `short`, no `moving_piston`** anywhere.
- **Item**: `zc:sticky_piston` block item exists (stack via
  block-item default `[verify 64]`). **No recipe** produces
  piston or sticky piston, and no slimeball item exists
  (`grep slime_ball crates/` empty) — Survival-unobtainable.
- **Engine** (`crates/zc-behavior/src/piston.rs`, 353 lines):
  `step_piston` extends when powered/retracted, retracts when
  depowered/extended; `PISTON_PUSH_LIMIT = 12`, all-or-nothing
  scan, farthest-first commit, head placed/removed, sticky
  pull of the single movable block at head+1, neighbour
  wakeups, self-repower rescheduling, chunk-border atomicity.
  Classification is data-driven via `PushReaction`
  (Destroy→poppable, Block→immovable, Normal/PushOnly→movable)
  plus special cases (primed TNT, head, command block,
  extended base immovable; fluids/wire/torches/lever poppable).
  Tests exist (`tnt_piston_tests.rs`: push 1/12, fail on
  13/immovable, sticky pull, obsidian not pulled, head-cell
  power ignored, pushed retracted piston keeps state;
  command-block immovability both ways).
- **Placement** (`crates/zc-sim/src/interaction.rs`): retracted,
  stickiness preserved — but facing is `facing_from_look(look)`,
  i.e. **the way the player looks, exactly opposite** to
  Minecraft's toward-the-player rule. Live bug for both piston
  kinds, not a missing feature.
- **Powering**: `is_piston_powered` checks adjacent sources/
  wire/strongly-powered solids, ignoring the head cell —
  correct as far as it goes, but **no quasi-connectivity/BUD**:
  power that would feed the cell above is invisible.
- **Timing/entities**: extension/retraction are **instant**
  single-step edits — no 2-tick motion, no `moving_piston`,
  no short-pulse block-dropping, no entity pushing/
  suffocation/bounce, no extend/contract sounds.
- **Adhesion**: slime/honey block rows+tiles+items exist, but
  the engine is purely linear — pushing/pulling slime/honey
  drags nothing adjacent; no slime-vs-honey non-stick rule.
  (Owner-deferred system, see §1.)
- **Classification bugs**: `PushOnly` is treated as fully
  Movable, so a sticky piston would **pull** glazed-terracotta-
  class blocks it must leave; Destroy-reaction blocks pop to
  air **without drops** (code comment says so; the
  `PushReaction::Destroy` doc itself says "destroyed (drops)").
  Block-entity immovability relies on each row's push flag —
  no systematic guarantee `[verify chest/furnace-class rows]`.
- **Tiles/shape**: meshing gives every base the `PISTON_TOP`
  tile on the facing face (sticky indistinguishable from
  normal — `piston_top_sticky` unused) and `PISTON_SIDE` on
  all other faces (no `piston_bottom` back, no `piston_inner`
  extended sides); head is one tile on all faces. Resource
  pack lists only `piston_side/piston_top/piston_head`.
  Extended base and head are full opaque cubes (opacity 15,
  `BlockShape::FullCube`) — no shortened base, plate/arm head,
  or directional opacity; map colour is the default 0 and
  sound the default Stone, both wrong/unverified.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/drop | 12 + item, self-drop, no gate | all present, 1.5/1.5 pickaxe | — |
| Placement facing | toward player | look direction (inverted) | **bug** |
| Push/pull core | ≤12, all-or-nothing, pull 1 | implemented + tested | — |
| Quasi-connectivity | Java BUD behaviour | absent | system |
| Timing | 2gt moving, short-pulse drop | instant edits | system |
| Head/moving blocks | type normal/sticky, moving_piston | 6 shared heads, no moving | shared |
| Slime/honey adhesion | branching drag, ≤12 | linear only (deferred) | system |
| Entities | pushed/suffocated/bounced | untouched | system |
| PushOnly pull | never pulled | pulled (Movable) | **bug** |
| Destroy drops | item drops | pops, no drop | **bug** |
| Tiles | sticky top, bottom, inner | top+side only | 3 tiles |
| Shape/opacity | shortened base, plate head | full opaque cubes | shape wave |
| Map/sound | `[verify]` / wood+extend sounds | 0 / Stone default | row data |
| Recipe | slimeball+piston shapeless | none, no slimeball | Survival source |

## 4. Plan (dependency-ordered; registration first, systems later)

1. **XS fixes, no allocation**: invert piston placement facing
   (toward player, both kinds; pin 6 look directions in
   tests); split `classify_piston_block` by push vs pull so
   `PushOnly` is immovable-to-pull; make Destroy-reaction
   pops spawn the block's drop. Owner: `zc-sim` + `zc-behavior`.
2. **Tiles (3 new, counts only)**: `piston_top_sticky` for
   sticky facing face, `piston_bottom` for back face,
   `piston_inner` for extended-base sides; head faces split
   (plate top sticky/normal, arm sides) once head type exists.
   Faithful f32/f64 verified single-frame. Owner: `zc-meshing`
   + `zc-render` resource-pack list, in lockstep.
3. **Row data**: map colour + wood sound group once `[verify]`
   values are dump-checked; pin blast/hardness/no-gate tests.
4. **Crafting**: slimeball item + piston shaped recipe +
   sticky shapeless recipe (needs iron/redstone/planks/
   cobblestone rows to resolve — check, don't assume).
5. **Shape wave (shared)**: extended-base shortened extents +
   head plate/arm in meshing and physics tables together,
   directional opacity; breaking extended base removes head.
6. **Systems later (owner-deferred)**: quasi-connectivity/BUD
   power check, 2-tick `moving_piston` + short-pulse dropping,
   sticky head type, slime/honey adhesion branching, entity
   push/suffocate/bounce, extend/contract sounds. Architecture
   note: the current instant-edit engine has no block-event/
   moving-block-entity concept, so timing parity is a redesign
   of `step_piston` into scheduled block events, not a tweak —
   do not fake it with delayed whole-step retries.

## 5. Owner questions

- Fix placement inversion now (changes muscle memory of
  existing worlds/builds) or bundle with the tile wave?
- `--` criteria: recommended held until placement + tiles +
  recipe land and quasi-connectivity/timing are decided;
  adhesion stays deferred per «لا كمل بعدين» and should not
  block `--` if the owner agrees it is system scope.
