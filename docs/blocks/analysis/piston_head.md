# Piston Head — deep analysis

Block: `minecraft:piston_head`. ZaCraftntion: **partially
implemented, not absent** — 6 facing-only head states exist and
the piston engine places/removes them, but there is no
normal/sticky `type`, no `short`, no plate+arm shape, and no
head↔base break coupling. Analysis only: no code or BLOCK-LIST
change, no `--` claimed. Exact parity needs **18 new states**
(6 existing → 24) **/ 0 new items / 1 new tile**
(`piston_top_sticky`; `piston_top` and `piston_side` already
in the packs), plus shared shape/break-coupling work.
Faithful tiles verified in `~/workspace/faithful-ref`:
`piston_top.png`, `piston_top_sticky.png`, `piston_side.png`
— f32 all 32×32, f64 all 64×64, single frame each, none an
animated strip, no cropping needed. In-repo packs currently
carry only `piston_top`/`piston_side` plus a non-vanilla
`piston_head` tile (byte-identical to the in-repo
`piston_top`, md5-checked) — `piston_top_sticky` is missing
from both in-repo packs.

Target edition: **Java Edition** (Bedrock differs:
waterloggable pistons/heads `[verify]`, movable block
entities, no quasi-connectivity — none of that is to clone).

## 1. Minecraft spec (Wiki semantics; uncertain values `[verify]`)

- **Identity**: technical block occupying the cell in front of
  an extended piston base. Never placed directly, no item,
  not in the creative inventory `[verify pick-block result:
  piston / sticky piston by type]`, not craftable/traded.
  Exists only while its base is extended (or transiently
  during the 2-game-tick motion via `moving_piston`).
- **24 states**: `facing` (up/down/north/south/east/west) ×
  `type` (normal/sticky) × `short` (bool). `facing` matches
  the base's facing (points away from the base, toward the
  pushed blocks). `type` mirrors the base kind — sticky heads
  show the slime-coated plate face and are what a sticky
  piston pulls with. `short=true` is the transient shortened-
  arm form used while the piston is still extending/retracting
  `[verify exact trigger: set when the head is placed by the
  moving-block update before motion completes]`; a settled
  extended piston has `short=false`. Default state
  `facing=north, type=normal, short=false` `[verify]`.
- **Static row**: hardness **1.5**, blast resistance **1.5**
  `[verify]`, emission 0, not flammable `[verify]`,
  **not waterloggable in Java** (no `waterlogged` state;
  water cannot occupy the head cell — extension into water
  displaces/pops it per push rules `[verify fluid
  interaction]`). No drop of its own, ever.
- **Tool/harvest**: `mineable/pickaxe` for speed `[verify]`,
  no harvest gate. **Break coupling**: breaking the head
  breaks the whole piston — the base behind it is removed
  and drops the piston/sticky-piston item `[verify drop
  identity per type]`; breaking an extended base likewise
  removes the head and drops the base item. An orphaned head
  (base gone by other means, e.g. `/setblock`, explosion
  `[verify]`) is removed on block update rather than
  persisting `[verify]`. Fortune/Silk Touch irrelevant.
- **Shape**: not a full cube — a **head plate** (full 16×16
  face, 4/16 thick `[verify]`) at the far end of the cell
  plus a centred **arm** (4×4 cross-section `[verify]`)
  running back toward the base; `short=true` shortens the
  arm so it does not reach the base cell `[verify exact
  extents for both]`. Collision/selection use this composite
  shape; the plate face is the only full face. Directional
  opacity: light is blocked through the plate, passes around
  the arm `[verify per-face opacity/occlusion values]`. Not
  a redstone conductor; sturdy-face/support rules follow the
  plate face only `[verify]` — torches/wire cannot be
  supported by the arm sides, and blocks requiring support
  pop when the head retracts from under them `[verify]`.
- **Immovability**: a piston head is **immovable** — another
  piston can neither push nor pull it, and pushing into an
  extended piston (base or head) fails the whole extension.
  It also cannot be pushed by slime/honey adhesion chains
  `[verify]`. This is a classification trap: it must be
  immovable even though its hardness (1.5) is ordinary.
- **Powering/redstone**: the head is inert — it neither emits
  nor conducts power, and power arriving through the head
  cell does not power its own base (the base ignores its
  facing side). Observer/comparator do not read it specially
  `[verify]`; not a beacon base, not fuel/compostable.
- **Map colour / sound**: map colour `[verify]` (do not clone
  the current default 0); block sound type wood-class
  `[verify]`, shared with the base; extend/contract sounds
  belong to the base's motion, not the head.
- **Clone traps**: (a) `type` on the head, not just the base
  — a sticky head rendered normal (or vice versa) is a
  visible parity break and breaks pick-block/drop identity;
  (b) `short` is transient — a settled head left `short=true`
  leaves a visible gap at the base, and never setting it
  makes motion-phase rendering wrong once `moving_piston`
  exists; (c) break coupling in **both** directions, with
  the drop coming from the base kind, never a head item;
  (d) immovability despite ordinary hardness; (e) plate+arm
  shape for collision **and** light — a full opaque cube
  head suffocates/blocks light and entities wrongly;
  (f) head must vanish on retraction even when the pull slot
  is occupied by an immovable/push-only block (left behind),
  and must not delete a foreign block that replaced it.

## 2. Current ZaCraftntion state (grep-verified)

- **States/row**: only **6 head states** exist
  (`zc:piston_head_{facing}`) in
  `crates/zc-registry/src/builtin.rs`
  (`piston_head_state(facing)`, `is_piston_head`; comment
  admits "sticky-ness lives on the base"). All are
  `opaque_cube(..., 1.5, ToolTag::Pickaxe)` with blast 1.5
  and drop `None` set in `apply_minecraft_props` — hardness/
  blast/no-drop already match. **No `type`, no `short`, no
  `moving_piston`** anywhere in `crates/`. Map colour is the
  default 0 and sound the default Stone, both wrong/
  unverified.
- **Item**: correctly **no head item** — `crates/zc-items`
  registers only `zc:piston` and `zc:sticky_piston` block
  items. No pick-block path found for heads `[verify]`.
- **Engine** (`crates/zc-behavior/src/piston.rs`):
  `try_extend` places `piston_head_state(facing)` in the
  front cell (same head for normal and sticky bases) and
  flips the base to extended, instant single-step edits —
  no 2-tick motion, so `short` has no moment to exist.
  `retract` removes the head only if the cell still holds
  exactly the expected head state (foreign blocks preserved
  — regression-tested, `roast_r6_regressions.rs`), sticky
  pull writes the pulled block into the head cell.
  `classify_piston_block` special-cases `is_piston_head` as
  **Immovable** (also extended bases) — immovability already
  correct, for both push and pull.
- **Break coupling**: **absent**. No code links head and base
  on break: mining the head leaves an extended base with no
  head (which then retracts cleanly only because `retract`
  tolerates a missing head), and mining an extended base
  leaves an orphaned head floating in the front cell
  forever — nothing removes it on update. Grep shows no
  break/mine hook referencing `is_piston_head` in
  `zc-sim`/`zc-behavior` outside classification/powering.
- **Shape/opacity**: head is a **full opaque cube** (opacity
  15, `face_occlusion = ALL`, `BlockShape::FullCube`,
  collision on) — same for the extended base. No plate/arm
  geometry in meshing, physics, or lighting; `BlockShape`
  has no directional/composite variant (only Empty/FullCube/
  SlabBottom/SlabTop/NonFull/Cross), so plate+arm needs a
  shape-system extension, not just a row flag. Extended
  piston today is two full cubes — entities/light treat it
  as a 2-block solid wall.
- **Tiles**: meshing (`crates/zc-meshing/src/tiles.rs`) maps
  every head face to the single `PISTON_HEAD` tile; resource
  pack lists `piston_side/piston_top/piston_head`. So the
  plate face, arm sides, and sticky variant are
  indistinguishable — a sticky head looks exactly like a
  normal one, and the arm sides show the plate texture.
  Faithful `piston_top` (plate, normal), `piston_top_sticky`
  (plate, sticky), and `piston_side` (arm sides, sub-region
  `[verify UV crop]`) verified f32+f64 single-frame in
  `~/workspace/faithful-ref`; only `piston_top_sticky` is
  missing from the in-repo packs.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 24 (facing×type×short) | 6 (facing only) | **18 states** |
| Item/drop | none, no drop | none, drop `None` | — |
| Hardness/blast/tool | 1.5 / 1.5 / pickaxe, no gate | same | — |
| Type (sticky head) | plate face + identity | base-only, invisible | states+tile |
| Short variant | transient during motion | absent (instant edits) | system |
| Shape | plate 4/16 + arm, short arm | full opaque cube | shape wave |
| Opacity/light | directional, around arm | opacity 15 all faces | shape wave |
| Break coupling | head↔base, base drops | neither direction | **bug** |
| Orphan head | removed on update `[verify]` | persists forever | **bug** |
| Immovability | push/pull immune | special-cased Immovable | — |
| Waterlogging | none (Java) | none | — |
| Tiles | top / top_sticky / side-arm | one tile all faces | 1 tile + UV split |
| Map/sound | `[verify]` / wood-class | 0 / Stone default | row data |
| Pick-block | piston by type `[verify]` | none found | small |

## 4. Plan (dependency-ordered; registration first, systems later)

1. **States (18 new, counts only)**: expand head layout to
   facing×type×short (24 total), helpers for type/short
   alongside `piston_head_state/is_piston_head`; engine
   places type matching the base, settled `short=false`.
   Registration-first: `short=true` states exist but stay
   unplaced until motion timing lands. Owner: `zc-registry`
   + `zc-behavior` placement/retract expected-head checks
   (must accept the matching type, still preserve foreign
   blocks).
2. **Tiles (1 new)**: add `piston_top_sticky` to both packs;
   meshing splits head faces — plate face `piston_top` /
   `piston_top_sticky` by type, arm sides `piston_side`
   sub-region `[verify UV]`, plate back/arm end per model
   `[verify]`. Retire or repurpose the non-vanilla
   `piston_head` tile in lockstep (`zc-meshing` +
   `zc-render` resource-pack list). Faithful f32/f64
   verified single-frame, no strip cropping.
3. **Break coupling (XS, no allocation)**: breaking a head
   removes the matching extended base behind it and drops
   the base-kind item; breaking an extended base removes
   its head; orphaned head (no matching base behind)
   removed on neighbour update `[verify vanilla trigger]`.
   Pin both directions + drop identity in tests. Owner:
   `zc-sim` break path + `zc-behavior` update hook.
4. **Row data**: map colour + wood sound group once
   `[verify]` values are dump-checked; pin
   hardness/blast/no-drop/immovable tests per type.
5. **Shape wave (shared with extended base)**: plate+arm
   extents (normal and short) in meshing, physics collision,
   and directional opacity together; extended base shortened
   in the same wave so the arm visually meets it. Needs a
   composite/directional `BlockShape` extension — architecture
   decision, not a row tweak; do not fake with `NonFull`
   (loses plate-face occlusion/support semantics).
6. **Systems later (owner-deferred)**: 2-tick `moving_piston`
   motion that actually uses `short=true`, entity push/
   suffocation against the plate, extend/contract sounds.
   Registration of `short` states in step 1 must not be
   reported as motion parity.

## 5. Owner questions

- Register all 24 states now (short included, unplaced) or
  only the 12 settled type states until `moving_piston`
  timing is scheduled?
- `--` criteria: recommended held until type states + sticky
  tile + break coupling land; shape wave and `short` motion
  are shared-system scope and should not block `--` if the
  owner agrees.
