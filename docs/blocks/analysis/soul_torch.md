# soul_torch — deep analysis and exact-parity plan

Status: studied 2026-12-26. `soul_torch` is absent from ZaCraftntion
entirely (no state, item, tile, or recipe; `grep soul_torch crates/`
is empty). This document is analysis only: it allocates no IDs,
changes no code or BLOCK-LIST, and does not claim `--`. Landing the
family needs **5 states, 1 item, 1 tile** (standing + 4 wall facings,
one shared Faithful texture), but only as part of the torch-family
machinery pinned in `torch.md` / `wall_torch.md` — landing a lone
standing cube-row first would clone every known torch defect at
emission 10.

Target edition: **Java Edition**. Bedrock underwater/coloured torches
are out of scope.

Sources: local PrismarineJS minecraft-data dumps (Java 26.1 and
1.21.11 `blocks.json`), Minecraft Wiki "Soul Torch", and the current
ZaCraftntion code cited inline. Companion analyses: `torch.md`,
`wall_torch.md`, `soul_soil.md`, `soul_sand` (wave 26).

## 0. Verdict in one paragraph

Soul torch is the ordinary torch with exactly three deltas: emission
**10 instead of 14**, a recipe with a third ingredient (soul sand or
soul soil), and membership in the `piglin_repellents` tag. Everything
else — two blocks (`soul_torch` 1 state + `soul_wall_torch` 4 facing
states), one item, instant break, no collision, sturdy-face
attachment, support pop, water wash-away with drop, lava destruction
without drop, piston pop with drop — is the torch family contract.
The trap is therefore not soul-specific complexity; it is landing
soul torch *before* the family machinery exists and shipping a
floating, waterproof, ceiling-mountable blue torch, or landing it
with emission copied from the ordinary torch (14), which silently
breaks its two defining negatives: it must **not melt snow/ice** and
its spawn-safe radius is 9 taxicab steps, not 13. The piglin-repel
identity has no consumer at all today (no piglin entity), so the tag
membership must be recorded as data now and consumed when piglins
land — never faked with a torch-side aura hack.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Java value |
|---|---|
| Standing block | `minecraft:soul_torch`, **1 state**, no properties |
| Wall block | `minecraft:soul_wall_torch`, **4 states**, `facing=north/south/west/east` |
| Item | `minecraft:soul_torch` only; wall form drops the soul torch item |
| Stack | 64 |
| Hardness / blast resistance | 0 / 0 |
| Breaking | instant, hand or any tool, always drops one soul torch, no durability cost |
| Light emission | **10** both forms (ordinary torch 14, redstone torch 7) |
| Light filtering | transparent, `filterLight 0` |
| Collision | none (`boundingBox: empty`) |
| Outline/model | same 2×10×2 px element as torch; wall form tilted −22.5° (see `wall_torch.md` §1.4) |
| Sound type | wood |
| Map colour | 0 NONE |
| Flammable / catches from lava | No / No |
| Note-block instrument | default harp |
| Block tags | `piglin_repellents`, `wall_post_override` (standing form) |
| Redstone | no signal, not a conductor |
| Waterloggable | No (Java); cannot be placed into water/lava |

Dump check: 26.1 lists `soul_torch` as block 290 / state 7006 and
`soul_wall_torch` as block 291 / states 7007–7010; 1.21.11 has the
same shape at block 289 / state 6805 and block 290 / states
6806–6809. Both agree: hardness 0, resistance 0, stack 64,
transparent, `emitLight 10`, `filterLight 0`, empty collision, drop
= soul torch item. Only numeric ids moved between versions.

`facing` semantics are the torch family's: direction the top leans,
away from the support; support cell is `pos - facing`. Do not
re-derive; reuse the wall-torch convention and its sign pin.

### 1.2 Obtaining

- Crafting: coal **or charcoal** + stick + soul sand **or soul
  soil**, shaped vertical column of three, yields **4 soul
  torches**. The three-high column does not fit the 2×2 inventory
  grid — a crafting table is required (unlike ordinary torches).
  Ingredient order top-to-bottom: coal/charcoal, stick, soul
  sand/soil **[verify exact pattern orientation from Mojang recipe
  data when shaped crafting lands]**.
- Ingredient in: soul lantern (8 iron nuggets around a soul torch).
  Soul lantern shares emission 10 and the piglin-repel tag; it is a
  separate block analysis, but the recipe consumer should be pinned
  here so the item is not a dead end.
- No natural generation as a placed block of consequence; supply is
  crafting from Nether soul sand/soil. Both ingredients already
  exist as rows in ZaCraftntion (`zc:soul_sand`, `zc:soul_soil`,
  items included), so the recipe is landable the day the item lands,
  modulo charcoal (absent, shared with ordinary torch) and shaped
  patterns (shared crafting limitation).

### 1.3 Light behaviour and the two negatives

- Emission 10 at the torch cell, −1 per taxicab step: level 1
  reaches 9 steps. Spawn-safety (block light ≥1) radius is the
  9-step diamond, clipped by geometry.
- **Does not melt snow or ice.** Ordinary torch melts snow layers
  within taxicab 2 and ice within taxicab 3 because local light
  exceeds the melt threshold; soul torch at 10 stays below it
  everywhere. This is a light-level consumer contract, not a
  soul-torch special case: melt checks must key on local block
  light, and the soul torch pins the negative test (snow/ice beside
  a soul torch never melts from it; beside an ordinary torch it
  does). Landing emission 14 by clone would break this silently.
- Held/dropped soul torch items emit no dynamic light (vanilla).
- Particles: blue soul flame + smoke at the head; cosmetic,
  client-side, no particle system exists yet (shared deferral).

### 1.4 Piglin repellent identity

- Soul torch (both forms) is in `piglin_repellents` alongside soul
  lantern, lit soul campfire, and soul fire. Idle piglins avoid
  pathing near repellent blocks; **piglin brutes are not repelled**,
  and a piglin already hostile/chasing ignores the repellent.
  Exact avoidance radius and pathfinding penalty **[verify from
  decompiled piglin AI when piglins land]** — do not invent numbers.
- This is an AI consumer of a tag, not a block behaviour: the torch
  does nothing per-tick. ZaCraftntion has no piglin, no tag system,
  and no mob pathfinding avoidance, so today the correct landing is
  recorded membership data (explicit set/predicate, never derived
  from emission or name substring) plus a pinned negative: soul
  *sand/soil blocks themselves* are not repellents, only the lit
  soul-fire family is.

### 1.5 Placement, support, fluids, pistons

Identical to the torch family contract (`torch.md` §1.3/§1.5,
`wall_torch.md` §1.2/§1.3), restated as pins:

- Top face of a sturdy support → standing; side face → wall form
  facing away from support; underside never places; invalid-surface
  snap fallback per the family placement search.
- Support loss (mined, exploded, piston-moved, converted) → pop and
  drop one soul torch item, on every edit path.
- Water flowing into the cell → washed away, drops item. Lava
  flowing in → destroyed, no drop. Cannot be placed into fluids.
- Piston push or push-into-cell → pop with drop; never pushed,
  does not count toward the 12-block limit
  (`PushReaction::Destroy`).
- Blast 0: destroyed by any explosion reaching it; drop follows
  generic explosion decay (shared explosion rework).
- Falling-block interactions as ordinary torch (rest/break/
  fall-through), torch survives.

## 2. Current ZaCraftntion implementation

### 2.1 What exists to reuse

- **Ordinary torch row** `zc:torch` state 18: opacity 0, emission
  14, cutout, `NonFull`, no collision, hardness 0; props arm wood
  sound, `PushReaction::Destroy`, `spawn_surface = false`, blast 0,
  map 0 by default. Soul torch is this row with emission 10 and a
  different key/drop — the def/props shape is proven.
- **Lighting engine** consumes emission generically with
  fixture-tested taxicab falloff; emission 10 needs zero lighting
  changes.
- **Ingredients**: `zc:coal`, `zc:stick`, `zc:soul_sand`,
  `zc:soul_soil` items all exist; the recipe engine's `any_of`
  groups can express soul-sand-or-soil (and coal-or-charcoal once
  charcoal exists). Ordinary torch recipe (coal + stick → 4,
  `needs_table: false`) is the template; soul torch differs by the
  third ingredient and `needs_table: true`.
- **Tiles**: Faithful `soul_torch.png` verified present in both
  f32 and f64 clones; not yet copied into either bundled pack
  (packs carry `torch_top/side/bottom` only). One new tile serves
  all five states if the three-tile split is mirrored as
  top/side/bottom crops of the soul texture — or one tile with UV
  windows if the multi-box model wave lands first; parent decides
  with the wall-torch geometry.
- **Geometry/targeting**: standing extents 7/16..9/16 × 0..10/16
  exist in meshing + physics for `zc:torch`; soul standing form
  reuses them verbatim.

### 2.2 What is missing or wrong

1. **The block itself.** No standing state, no wall states, no
   item, no tile in packs, no recipe. Creative inventory, `/give`,
   and crafting all dead-end.
2. **Every family defect would be inherited by clone.** No wall
   form, no sturdy-face placement gate, placement into fluids
   allowed, no support pop, fluids dammed instead of washing away,
   piston pop drops nothing (`torch.md` §2.2 items 1–6). Soul torch
   must land *with or after* the family machinery, parameterised by
   (emission, item key, tile), not as a copy-pasted second torch.
3. **No piglin consumer.** No piglin/brute entity, no repellent
   tag/set, no avoidance pathfinding. The identity is recordable
   data only today.
4. **No soul lantern.** The recipe consumer does not exist; soul
   torch would be a lighting dead end until it lands (acceptable,
   recorded).
5. **Charcoal absent** (shared): recipe's coal-or-charcoal
   alternative unrepresentable until furnace/smelting.
6. **No particles, no melt consumers** (shared deferrals; melt
   negative pinned in §1.3 for the snow/ice waves).
7. **Creative-inventory flooding risk**: five states must surface
   as one soul torch entry, same semantic hiding as wall torch and
   log/leaves variants.

## 3. Gap table

| Area | Java | ZaCraftntion today | Severity |
|---|---|---|---|
| Standing state | `soul_torch`, emission 10 | absent | H |
| Wall states | `soul_wall_torch` ×4 | absent (family-wide) | H |
| Item/recipe | 4 per craft, table required | absent; ingredients exist | M |
| Emission/falloff | 10, level 1 at 9 steps | engine ready, no emitter | — once row lands |
| Snow/ice melt | never melts | no melt consumer; negative unpinned | defer, pin now |
| Piglin repel | tag member, brutes immune | no piglin/tag/pathfinding | defer, record data |
| Placement support | sturdy top/side, snap | none (family-wide) | H (shared) |
| Support loss / wash / piston | pop + drop; lava no drop | float/dam/no-drop (family) | H (shared) |
| Tile | Faithful `soul_torch.png` | in clones, not in packs | XS |
| Soul lantern consumer | 8 nuggets + soul torch | absent | defer |
| Particles | blue flame + smoke | no particle system | defer |

## 4. Exact-parity plan (dependency order)

1. **Torch-family machinery first** (`torch.md` §4 steps 1–7):
   sturdy-face query, wall-state allocation pattern, placement
   selection, support pop, fluid wash policy, piston drops, tilted
   wall geometry. Parameterise the family by descriptor
   (standing key, wall key prefix, emission, item key, tile set)
   so ordinary, soul, and redstone torches are rows, not clones.
   Redstone torch additionally carries power semantics; soul torch
   must explicitly *not* inherit them.
2. **Registry rows** (`zc-registry`, append-only, parent allocates
   ids): standing `zc:soul_torch` + four `zc:soul_wall_torch/
   facing_*`, emission 10, opacity 0, cutout, `NonFull`, no
   collision, hardness 0; props arm shared with torch family
   (wood, Destroy, no spawn surface, blast 0, map 0), drop forced
   to `zc:soul_torch` on all five states. Family predicate helpers
   extended, not duplicated.
3. **Item + recipe** (`zc-items`): `block_item("zc:soul_torch",
   standing state)`, stack 64; recipe coal + stick + any-of
   {soul_sand, soul_soil} → 4, `needs_table: true`. Charcoal joins
   the coal any-of when it lands. Shaped column pattern with the
   shared crafting-grid work.
4. **Tile** (`zc-meshing` + packs): copy Faithful `soul_torch.png`
   into both packs (crop first frame if animated strip — verify
   dimensions on copy); map per face mirroring the ordinary torch
   split, or single-tile UV windows if the model wave has landed.
   Atlas cost 1–3 tiles depending on that choice; parent allocates.
5. **Repellent data**: explicit `piglin_repellents` membership set
   in registry (soul torch both forms now; soul lantern/campfire/
   fire join as they land), consumed later by piglin AI. Pin the
   negatives: soul sand/soil not members, ordinary/redstone torch
   not members, brutes ignore the set.
6. **UI**: one creative entry (standing form), wall variants hidden
   semantically via the family predicate.
7. **Deferred consumers, recorded not faked:** piglin avoidance AI,
   soul lantern block/recipe, blue-flame particles, snow/ice melt
   negative test with those blocks, charcoal recipe alternative.

## 5. Test pins

- Registry: five states emission 10 (not 14 — clone pin), opacity
  0, no collision, hardness 0, blast 0, map 0, push Destroy, drop
  `zc:soul_torch` from every state including wall forms.
- Light: falloff `max(0, 10 - Manhattan)` fixture; level 1 at
  exactly 9 steps, 0 at 10; ordinary torch beside it still 14.
- Placement matrix inherited from torch family with soul item:
  top → standing, each side → wall facing away from support
  (sign pin), underside refused/snapped, into water/lava refused,
  item consumed only on success.
- Support/fluids/piston: support mined → pop + soul torch drop;
  water wash → drop; lava → no drop; piston push → drop, not
  counted toward 12.
- Recipe: coal and (when landed) charcoal × soul sand and soul
  soil each yield 4; requires table (2×2 inventory craft refused);
  ordinary torch recipe unchanged.
- Repellent set: soul torch standing+wall members; soul sand,
  soul soil, ordinary torch, redstone torch non-members.
- Melt negative (with snow/ice waves): snow layer and ice adjacent
  to soul torch unchanged over time; same setup with ordinary
  torch melts.
- Creative inventory shows exactly one soul torch entry.

## 6. Owner questions and uncertainties

1. **Land with the torch-family wave or after?** Recommend: soul
   torch rides the same wave as wall torch/support machinery as
   the descriptor's second row — it is the cheapest proof the
   family parameterisation is real, and prevents a second
   floating-torch defect class. Landing it standalone first is
   fake parity at emission 10.
2. **`--` criteria:** recommend holding until family placement/
   pop/wash + recipe + emission-10 pins land; piglin AI, soul
   lantern, particles, and melt consumers as named deferrals. The
   repellent identity cannot be `--`-blocking while piglins do not
   exist, but the recorded set membership must land with the row.
3. Uncertainties flagged, not asserted: exact shaped-recipe column
   orientation, piglin avoidance radius/penalty, soul tile
   animation-strip dimensions in Faithful packs. All are data
   pulls at implementation time, none should be guessed.
