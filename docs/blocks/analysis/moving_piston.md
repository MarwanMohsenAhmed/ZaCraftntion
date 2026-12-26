# Moving Piston — deep analysis

Block: `minecraft:moving_piston`. ZaCraftntion: **absent, and
not a registrable cube** — this is the technical block-entity
block that exists only during the 2-game-tick travel of a
piston head / pushed / pulled block. Registering 12 inert
opaque cubes under this name would fake parity: without the
block entity carrying the moved state and progress there is
nothing correct to render, collide with, break, save, or
finalise. Analysis only: no code or BLOCK-LIST change, no
`--` claimed. Exact parity needs **12 new states / 0 new
items / 0 new tiles / 1 block-entity record type**, plus the
shared piston-timing redesign counted here as architecture,
not as tiles. Tiles verified: **none of its own** — both
Faithful clones (`~/workspace/faithful-ref/f32|f64/.../block/`)
contain exactly five piston textures (`piston_bottom`,
`piston_inner`, `piston_side`, `piston_top`,
`piston_top_sticky`; 32×32 / 64×64, single frame) and no
`moving_piston.png`; the moving block renders the *carried*
block's model, offset by progress.

Target edition: **Java Edition** (Bedrock moves block
entities and differs in timing/short-pulse behaviour —
none of that is to clone).

## 1. Minecraft spec (Wiki semantics; uncertain values `[verify]`)

- **Identity**: technical, transient block placed by the
  piston engine, never by a player. It is the in-flight
  form of (a) the piston head, (b) each pushed block, and
  (c) the single block a sticky piston pulls. It is **not
  a real placeable block**: no item form, not in the
  creative inventory, no recipe, no loot table / drop,
  pick-block yields nothing useful `[verify]`, and
  `/setblock`-placing it without its block entity gives an
  invisible, non-functional shell that does not animate or
  finalise into anything `[verify exact cleanup]`. Clone
  trap: giving it an item, a drop, or a placeable cube row
  is wrong in every mode.
- **12 states**: `facing` (up/down/north/south/east/west)
  × `type` (`normal`/`sticky`), default
  `facing=north, type=normal` `[verify default]`. `type`
  records the *driving piston's* stickiness (it selects
  the head texture for the source cell), not a property
  of the carried block. No `extended`, no waterlogged
  state in Java `[verify]`.
- **Block entity** (the actual payload): carries the
  **moved block state** being transported, the movement
  direction, **progress** (0 → 1 over the travel), an
  extending-vs-retracting flag, and a source flag marking
  the head cell `[verify NBT field names: blockState /
  facing / progress / extending / source]`. Without this
  record the state alone cannot say *what* is moving,
  *which way*, or *how far along* it is — the core reason
  this block cannot be faked as registry rows.
- **2-tick animation**: extension/retraction travel takes
  **2 game ticks**; progress advances in half-steps
  (0, 0.5, 1) `[verify tick phasing / render interpolation
  between ticks]`, then each moving cell finalises into
  its carried state (head cell → `piston_head` with
  matching `type`, pushed cells → their own states,
  pulled cell → the pulled state; a retracting normal
  head finalises to air `[verify]`). Up to **13 moving
  cells** exist at once per extension (12 pushed + head
  source); sticky retraction moves the pulled block (and
  the head) `[verify exact cell count]`. Destination
  cells are occupied for the whole travel — other blocks
  cannot be placed into them and another piston cannot
  push through them mid-flight `[verify placement rule]`.
- **Entity pushing**: the moving block's collision shape
  sweeps with progress and **pushes entities** in the
  travel direction (players, mobs, items, falling
  blocks `[verify per-entity-class]`); an entity that
  cannot be displaced can end up inside the finalised
  block and take suffocation damage. Entities standing
  on a horizontally/vertically moving block are carried
  `[verify carrying vs sliding]`, and moving slime/honey
  add bounce/carry behaviour (owner-deferred adhesion
  physics, 2026-12-26: «لا كمل بعدين»). This is the
  mechanism behind piston entity conveyors, elevators,
  and suffocation traps — an instant-edit engine has
  none of it.
- **Breaking behaviour**: hardness **-1** (unbreakable by
  mining) and very high blast resistance `[verify both
  numbers]`, so in Survival it simply cannot be mined
  out from under a moving block. If it is removed by
  other means (creative break, explosion edge cases,
  commands, breaking the driving base mid-travel), the
  carried block finalises in place rather than dropping
  or vanishing `[verify per removal path — this decides
  several dupe/loss edge cases]`. Breaking the extended
  base during travel drops the piston and the head/moving
  cells resolve without duplicating the carried block
  `[verify]`.
- **Immovable**: push reaction is **Block** — another
  piston encountering a moving piston fails to extend
  (it does not count as a movable block toward the 12,
  it blocks the line), and a sticky piston never pulls
  one. Extended bases/heads are likewise immovable, so a
  piston mid-travel is a hard obstacle for 2 ticks.
- **Short-pulse interactions**: because travel takes
  2 ticks, a power pulse shorter than **3 game ticks**
  `[verify threshold]` can make a sticky piston push its
  block out and fail to pull it back (block dropping) —
  the retraction starts before extension finalises and
  the would-be pulled block is still a moving piston, so
  there is nothing to grab. Related traps: re-powering
  mid-retraction, 0-tick / instant-finalisation tricks
  where a second block event forces moving blocks to
  finalise early `[verify mechanism and whether to clone
  0-tick behaviour at all]`, and update-order dependence
  when two pistons share a moving cell's neighbourhood.
  None of these can exist without real moving cells;
  they must not be simulated by special-casing pulse
  lengths in an instant engine.
- **Static row negatives**: emission 0, not a redstone
  conductor, no sturdy face / support for torches, wire,
  or attached blocks `[verify]`, mobs do not spawn on it,
  map colour none `[verify]`, no flammability, not
  waterloggable `[verify]`. Light/opacity follows the
  carried block rather than a fixed row value `[verify]`
  — another property a static registry row cannot hold.
- **Rendering**: no own tile/model; the carried block's
  model is drawn translated from source cell toward
  destination by progress (head source cell draws the
  head plate+arm, sticky variant by `type`), with
  partial-face culling against the cell it is leaving/
  entering `[verify culling rules]`. A carried state
  that is air/invalid renders nothing `[verify]`.

## 2. Current ZaCraftntion state (grep-verified)

- **Absent entirely**: `grep -Rni moving_piston crates/`
  is empty; no states, no item (correctly), no tiles
  (correctly), and no block-entity concept anywhere —
  `grep -Rni 'block.?entit' crates/` finds only a
  command-block text stand-in in the viewer example.
  `ChunkSection` (`crates/zc-world/src/section.rs`)
  stores only a `[u16; 4096]` state array plus light
  nibbles: there is nowhere to put a carried state,
  progress, direction, or source/extending flags.
  `zc-save` likewise persists chunks + a special-cased
  command-block section + entities; no generic
  per-cell payload section exists.
- **Instant push today — confirmed**: `step_piston` in
  `crates/zc-behavior/src/piston.rs` (353 lines) commits
  the whole motion in one scheduled update: pushed
  blocks are shifted farthest-first, head placed, base
  flipped to extended (and symmetrically on retract,
  sticky pull included). There is no intermediate cell,
  no progress, no finalisation step. Note the trap:
  `PISTON_TICK_DELAY = 2` in `zc-behavior` is a
  *reaction delay* before the instant edit, **not** the
  2-tick travel — total timing and every mid-travel
  interaction differ from Minecraft even though the
  number 2 appears in both.
- **Classification**: `classify_piston_block` already
  returns Immovable for heads, extended bases, primed
  TNT, and command blocks, and `PushReaction::Block`
  rows are immovable — so a future moving state only
  needs to join the immovable special cases (or carry
  `PushReaction::Block`); no engine restructure there.
  But today nothing occupies destination cells during
  travel, so placement/other pistons see the *final*
  state immediately.
- **Entities untouched**: `zc-behavior` never touches
  entities by design (`BehaviorOutcome` carries edits,
  schedules, triggers, falling spawns, drops — no entity
  displacement channel); piston pushes therefore move
  blocks through entities with no pushing, carrying, or
  suffocation. `zc-physics` collision shapes are static
  per-state AABBs (`collision_shape(id, def)`), with no
  progress-dependent swept shape and no access to a
  carried state.
- **Meshing static**: `zc-meshing` tiles are chosen per
  state/face (`PISTON_SIDE/TOP/HEAD`); there is no
  offset/sub-cell animated mesh path, and the resource
  pack lists only the three piston tiles. A moving cell
  would currently mesh as whatever cube row it was
  given — visible proof that inert registration fakes it.
- **What does exist to build on**: the push/pull scan
  (≤12, all-or-nothing, farthest-first commit), neighbour
  wakeups, self-repower rescheduling, chunk-border
  atomicity, scheduled-update queue with priorities, and
  falling-block spawn channel — the *decision* half of
  the piston is done; only the *travel* half is missing.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 12 (`facing`×`type`) | none | 12 states |
| Item/drop/recipe | none, unobtainable | none | — (keep none) |
| Tiles | none own, renders carried | none | — (0 tiles) |
| Block entity | carried state+progress+flags | no BE storage at all | **architecture** |
| Travel | 2gt moving cells, then finalise | instant single-step edit | **architecture** |
| Reaction timing | block-event + 2gt travel `[verify]` | 2-tick delay then instant | timing redesign |
| Entity pushing | swept shape pushes/carries/suffocates | entities untouched | system |
| Breaking | hardness -1, carried finalises `[verify]` | n/a (no cell to break) | row + removal rule |
| Immovable | push reaction Block | classifier ready, no state | 1 special case |
| Short pulse | <3gt sticky block-dropping `[verify]` | impossible (no travel) | falls out of travel |
| 0-tick tricks | early finalisation `[verify]` | impossible | decide clone-or-not |
| Save/load | BE persisted mid-travel | no payload section | save format |
| Light/opacity | follows carried block `[verify]` | static row opacity only | lighting hook |

## 4. Plan (dependency-ordered; registration first, systems later)

Counts only, per programme rules. This block is the
exception that proves "registration first": the 12 states
must land **together with** the block-entity record, or
not at all — landing them alone as inert cubes would be
faking a system block, which is explicitly forbidden.
Until then it stays unstudied-in-code and never `--`.

1. **Block-entity storage (architecture, prerequisite)**:
   1 generic per-cell payload map in `zc-world`
   (pos → record), 1 record type for moving piston
   (carried `BlockStateId`, direction, progress step,
   extending flag, source flag); 1 new `zc-save` section
   with versioning; chunk unload/load must finalise or
   persist mid-travel cells deterministically `[verify
   Minecraft chunk-border behaviour]`. This same storage
   unblocks chest/furnace-class blocks later — design it
   generically, not piston-only. Owner: `zc-world` +
   `zc-save`.
2. **States (12 new, 0 items, 0 tiles)**:
   `zc:moving_piston_{normal,sticky}_{facing}` rows with
   hardness -1 / blast `[verify]`, `PushReaction::Block`,
   drop `None`, no item, non-placeable (excluded from
   placement/creative lists), emission 0, map colour 0.
   Helpers `is_moving_piston` / facing / type beside the
   existing piston helpers in `zc-registry`. Owner:
   `zc-registry`.
3. **Travel engine (redesign of `step_piston`)**: extend/
   retract decisions keep the existing scan, but commit
   becomes: write ≤13 moving cells + BE records, schedule
   finalisation 2 ticks out, then finalise into carried
   states with neighbour wakeups. Reaction delay vs
   travel phasing re-derived so total timing matches
   `[verify]`; short-pulse block-dropping and mid-travel
   re-power must fall out of the mechanism, not be
   special-cased. Removal of a moving cell (creative
   break, explosion, base broken) finalises the carried
   block per §1 `[verify]`. Owner: `zc-behavior`.
4. **Meshing/render (0 new tiles)**: moving cells mesh as
   the carried state's model offset by progress (head
   source cell uses head tiles, sticky by `type`);
   needs a per-cell dynamic-mesh path in `zc-meshing`/
   `zc-render` and render interpolation between the
   half-steps `[verify]`. Faithful packs need no new
   files. Owner: `zc-meshing` + `zc-render`.
5. **Physics/entities (system, owner-deferred adhesion)**:
   progress-swept collision shape for moving cells in
   `zc-physics`; entity displacement channel from
   `zc-behavior` outcome to `zc-entities` (push, carry,
   suffocation on finalise). Slime/honey bounce/carry
   stays deferred per «لا كمل بعدين». Owner: `zc-physics`
   + `zc-entities` + composition root.
6. **Lighting**: opacity/emission of a moving cell read
   from the carried state `[verify]`, relight on
   finalise. Owner: `zc-lighting`.

## 5. Owner questions

- Clone 0-tick / instant-finalisation piston tricks, or
  is plain 2-tick travel + short-pulse dropping enough
  for parity here?
- Land the generic block-entity storage with this block
  (also unblocks chest/furnace parity), or keep moving
  piston deferred until that storage is scheduled for
  another block?
- `--` criteria: recommended held until travel +
  finalisation + entity pushing land and are pinned by
  tests (12-push, sticky short-pulse drop, immovable
  mid-travel, break-base-mid-travel); registration of
  the 12 states alone must never earn it.
