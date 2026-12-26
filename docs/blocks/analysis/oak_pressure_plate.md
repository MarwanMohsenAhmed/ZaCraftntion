# Oak pressure plate — deep analysis

Status: studied 2026-12-26. `oak_pressure_plate` is absent from
ZaCraftntion: no states, no item, no recipe. It is the wooden-class
representative of the pressure-plate family, so this document pins
both the shared plate machinery (already analysed in
`stone_pressure_plate.md` — sensing seam, weak-all/strong-below
emission, sturdy-face support) and the four places where oak
**differs** from stone, each of which is a clone trap:

1. **Trigger predicate is any-entity, not living-only** — dropped
   items, arrows, XP orbs, fishing bobbers, minecarts and falling
   blocks all activate it. Our existing `ItemDrop` and
   `FallingBlock` entities are therefore first-class customers of
   the presence seam, not edge cases.
2. **Not flammable despite being wood** (Java: flammable No,
   catches fire from lava No). Copying the `*_planks` props arm
   (ignite 5 / burn 20) would be observably wrong.
3. **It is furnace fuel (300 ticks)** while the block itself does
   not burn — item-side data, crimson/warped plates excluded.
4. **Map colour 13 WOOD, instrument Bass** (not stone's 11 /
   bass drum).

This document is analysis only: it allocates no IDs, changes no code
or BLOCK-LIST, and does not claim the block is done (`--`). Landing
needs **2 states, 1 item, 0 new tiles** plus the shared plate
machinery. Do not land an inert row: a plate that cannot sense is a
fake, exactly as for stone.

Target edition: **Java Edition**. Bedrock differences (waterloggable
plates, lava ignition) are out of scope; Java plates are not
waterloggable and cannot be broken by fluids.

Sources used:

- Minecraft Wiki, "Wooden Pressure Plate" / "Pressure Plate"
  (any-entity trigger, flammability, map colours, instrument,
  generation, tags)
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`/`items.json`, identical shape both versions)
- `docs/blocks/analysis/stone_pressure_plate.md` (shared machinery;
  one correction below)
- Current ZaCraftntion code (`zc-registry/builtin.rs`,
  `zc-behavior/redstone.rs`, `zc-entities`, `zc-items`,
  `zc-meshing`, `zc-physics`)

**Correction to the stone analysis:** it states 18 plates / 14
wooden-class. The 26.1 dump has **16** `*_pressure_plate` blocks:
12 wooden-class (oak, spruce, birch, jungle, acacia, cherry,
dark_oak, pale_oak, mangrove, bamboo, crimson, warped), stone +
polished_blackstone (living-only), and light/heavy weighted. The
family descriptor sizing should use 16.

## Verdict

Same identity as stone — an entity sensor with a weak-all /
strong-below emission profile our boolean source model cannot
express — with a **wider trigger predicate that changes the seam
design**: the presence view fed into behaviour must carry *all*
entity classes (player, mobs, item drops, falling blocks, and
later projectiles/orbs/carts), with a per-plate predicate
(`LivingOnly | AnyEntity | Weighted{per}`), not a living-only
filter baked into the seam. If the seam is built for stone first
with living-only AABBs, oak forces a second redesign; build the
class-tagged view once.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition oak pressure plate |
|---|---|
| Block states | `powered` ∈ {false, true} = 2, default false |
| Dump identity | 1.21.11 block 260, states 6660–6661, item 767; 26.1 block 261, states 6861–6862, item 768 |
| Item form | Own item, stacks to 64, drops itself |
| Hardness / blast resistance | 0.5 / 0.5 (dump-verified, same as stone) |
| Tool | Axe fastest (`mineable/axe`); hand harvests, no correct-tool gate |
| Light emission / filtering | 0 / 0, transparent |
| Collision | None (non-solid; entity stands on block beneath) |
| Outline shape | 14×14 footprint centred (1/16 inset), height 1/16 unpowered, 1/32 powered |
| Map colour | 13 WOOD (same as oak planks; per-species table in §1.5) |
| Sound | Wooden pressure-plate click on/off (lower pitch than stone) |
| Flammable | **No**; catches fire from lava **No** (Java) — unlike oak planks (5/20) |
| Fuel | **300 ticks** (smelts 1.5 items), item-side; crimson/warped plates are not fuel |
| Push reaction | Destroy (piston pops it, drops item) |
| Waterloggable | No (Java); fluids flow around, never break it (dam behaviour) |
| Note-block instrument | Bass (wood class; stone plate is bass drum) |
| Recipe | 2 oak planks side by side → 1 plate, inventory-legal (2-wide); species-exact — mixed planks do not craft, output species = input species |
| Mob spawning | Mobs do not spawn on pressure plates |
| Tags | `pressure_plates`, `wooden_pressure_plates`, `wall_post_override` (fence/wall post shape override when placed on top — consumer absent, record only) |
| Generation | Plains village houses, trial chambers (incl. dispenser traps); species follows biome village (acacia savanna, spruce taiga/snowy) |

Texture: the model reuses the plain `oak_planks` texture on all
faces. Verified: no `*pressure*` file in Faithful f32/f64 block
textures, and `oak_planks.png` is already bundled in both packs.
So **0 new tiles**; meshing crops the planks tile to the
14×14×1/16 box, needing the sub-box UV cropping the mesher does
not do yet (shared with stone plate / wire UV deferral).

### 1.2 Activation (the identity, and the oak difference)

- **Who triggers: (almost) every entity** — players, mobs, armor
  stands, dropped items, arrows/projectiles, XP orbs, fishing
  bobbers, minecarts (the cart itself, unlike stone where only a
  passenger at a curved-rail corner can), boats, falling blocks.
  This is the wooden plate's whole purpose: item/arrow detection
  for sorting, traps and archery targets.
- **Exclusions**: spectator-mode players and marker entities
  neither trigger nor hold it. Java quirk: item frames / glow item
  frames cannot *initially* trigger a wooden plate but can *keep*
  an already-powered one powered `[verify against decompiled
  PressurePlateBlock entity predicate — trigger vs hold asymmetry
  is easy to lose]`. None of these entities exist here yet; the
  predicate shape (trigger set ≠ hold set) should be recorded in
  the descriptor now so it is not flattened later.
- **Detection box**: entity collision box intersecting the plate
  footprint extruded to **0.25 blocks tall** (not the 1/16 visual),
  same as stone. Fast entities can phase through between ticks.
- **On contact**: `powered=true` immediately (entity-inside event,
  same tick), wooden click sound. An item drop *resting* on the
  plate holds it powered indefinitely — with our item-drop pickup
  delay/despawn (6000 ticks) this is directly observable.
- **Release**: recheck every **20 game ticks** after activation;
  releases only when no qualifying entity intersects at a recheck.
  Minimum on-time up to 20 ticks by phase; stepping/removing the
  item does not release instantly. `[verify exact first-recheck
  scheduling, shared with stone analysis]`
- Count does not matter: signal is binary 0/15 however many
  entities stand on it (weighted plates differ).

### 1.3 Redstone emission

Identical to stone (see stone analysis §1.3): while powered,
**weak power 15** to all six direct neighbours + **strong power
to the block directly below only**; nothing when unpowered;
binary 0/15, no analog level. Wiring it as "another lever" in the
current boolean `source_powers_direction` would strongly power
sideways blocks — observably wrong.

### 1.4 Placement and support

Identical to stone (§1.4 there): sturdy top face only (rigid or
centre support shape; fences/walls/panes qualify, leaves/TNT do
not), side-click may snap to the floor beyond, support removal
pops it with drop, fluids never wash it away, piston destroys it
with drop. One oak-visible consequence: on top of an oak fence
the plate triggers without impeding passage, and
`wall_post_override` changes the fence/wall post shape beneath it
— both wait on fences existing.

### 1.5 Family context (design once, 16 plates)

| Class | Members (26.1) | Trigger | States | Notes |
|---|---|---|---|---|
| Wooden | 12 species incl. crimson/warped | Any entity | `powered` ×2 | Axe-fastest; fuel 300 except crimson/warped; not flammable |
| Stone class | stone, polished_blackstone | Living only | `powered` ×2 | Pickaxe-fastest; not fuel |
| Weighted | light (gold), heavy (iron) | Any entity, counted | `power` 0–15 | Recheck 10 ticks; strength = count / ceil(count/10); analog emission |

Per-species wooden map colours (Wiki): oak 13, spruce 34, birch 2,
jungle 10, acacia 15, cherry 36, dark_oak 26, pale_oak 14,
mangrove 28, bamboo 22 `[verify: planks analysis recorded bamboo
18 vs 22 conflict; Wiki plate table says 22 COLOR_LIGHT_GRAY —
resolve once for planks+plate together]`, crimson 53, warped 56.
These match the planks table in `apply_minecraft_props` except
bamboo — the descriptor should read the species table, not copy
oak's 13.

Descriptor shape (extends stone analysis):

```text
PressurePlateKind {
  trigger: LivingOnly | AnyEntity | Weighted { per: u8 },
  material: { hardness 0.5, blast 0.5, tool, map_color, sound,
              fuel_ticks, instrument },
  recipe_ingredient,   // species-exact planks / stone / ingots
}
```

## 2. Current ZaCraftntion state

- **Absent entirely**: grep finds no `pressure_plate` in `crates/`;
  only BLOCK-LIST entries (oak unmarked, stone studied). No
  states/item/recipe. Registry is at 926 builtin defs; allocation
  is the parent's, not claimed here.
- **Redstone sources today** (`zc-behavior/src/redstone.rs`):
  `source_powers_direction` is boolean — lever/redstone block
  strong 15 all directions, lit torch all-but-down.
  `is_strongly_powered_solid` / `is_neighbor_powering` /
  `compute_wire_power` consume it. No weak-vs-strong per-direction
  profile, no analog level: a plate cannot be expressed without
  the emission-profile redesign (shared with target, daylight
  detector, sculk sensor, comparator, weighted plates).
- **No entity sensing**: `zc-behavior` depends on registry+world
  only; nothing passes player/entity AABBs in. But the entities
  oak needs *already exist*: `zc-entities` `EntityKind::{Pig,
  Zombie, Villager, ItemDrop, FallingBlock}` + player in
  `zc-sim`. ItemDrop and FallingBlock are exactly the non-living
  triggers that distinguish oak from stone, so the any-entity
  predicate is testable the day the seam lands — no waiting on
  arrows/orbs/carts.
- **Clone traps in current code**:
  - `apply_minecraft_props` arm `_ if key.ends_with("_planks")`
    sets blast 3.0, ignite 5 / burn 20, spawn_surface true. A key
    `zc:oak_pressure_plate` does not match it (good), but anyone
    "fixing" props by widening that arm, or copying planks values
    by hand, imports flammability + wrong blast. Plate needs its
    own explicit arm: blast 0.5, map 13, Wood sound, ignite/burn
    0/0, push Destroy, spawn_surface false, drop self.
  - `carpet_def` is the nearest shape template (1/16 `NonFull`,
    no collision, opacity 0) but hardness 0.1, tool None, and
    full-footprint extents; plate is 0.5, Axe, 14×14 inset, and
    powered height halves to 1/32 — state-dependent extents do
    not exist yet.
  - `prop()` host is hardness 0 / Cutout — wrong class entirely.
- **Shapes**: `NonFull` extents duplicated in `zc-meshing`
  (`non_full_extents`) and `zc-physics` (`non_full_shape`),
  drifting (farmland lesson). No 14×14 box, no powered-height
  switch, no sub-box UV crop (planks tile would stretch).
- **Items/recipes**: `zc:oak_planks` exists as `fuel_block(300)`;
  recipe system (`Recipe{result,count,ingredients,any_of,
  needs_table}`) can express 2× oak planks → 1 plate,
  `needs_table: false`, species-exact by naming the ingredient
  (must **not** use the planks `any_of` group — that is the
  oak-slab species-leak bug pattern). Item row should be
  `fuel_block("zc:oak_pressure_plate", …, 300)`.
- **Placement**: `zc-sim` `try_place` is single-cell with support
  gates only for saplings/plants/wheat; no sturdy-top-face
  predicate, no snap-to-floor. Scheduled queue exists and can
  carry the 20-tick recheck.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | No entity-presence seam into behaviour, class-tagged for **all** entities (player/mobs/item drops/falling blocks now; projectiles/orbs/carts later) with per-plate trigger predicate | Blocker / identity |
| 2 | Emission profile weak-all + strong-below, level-carrying; boolean source model strong-powers sideways | Blocker / identity |
| 3 | Immediate activation on entity contact + 20-tick release recheck (item resting on plate holds it; removal releases ≤20 ticks later) | High |
| 4 | Sturdy-top-face support predicate + pop-with-drop; fluid dam immunity vs wash table; piston pop | High (shared wall torch/ladder) |
| 5 | 2 states + item (fuel 300) + species-exact recipe + explicit props arm (0.5/0.5, Axe, map 13, 0/0 flammable, Destroy, spawn false, Bass when instrument field lands) | Trivial once 1–2 land |
| 6 | Shape lockstep meshing+physics: 14×14×1/16, powered 1/32, no collision, cropped planks-tile UVs | Medium |
| 7 | Trigger/hold asymmetry (item frames), spectator/marker exclusions | Deferred (entities absent; record predicate shape) |
| 8 | Click audio, `wall_post_override` fence post, village/trial-chamber generation, comparator read | Deferred (no audio/fences/structures/comparator) |

## 4. Implementation plan (dependency-ordered)

1. **Emission profile** in `zc-behavior/redstone.rs`:
   `source_emission(state, dir) -> Option<Emission{level, strong}>`
   replacing boolean `source_powers_direction` (lever/block =
   strong 15 all; torch = strong 15 except down `[verify torch
   profile against current tests]`; plate powered = weak 15 all +
   strong below). Update `is_strongly_powered_solid`,
   `is_neighbor_powering`, `compute_wire_power`. Pin: plate on
   planks lights dust beside the planks; plate beside planks does
   not strong-power them; adjacent dust reads 15.
2. **Presence seam**: composition root builds a plain-data,
   class-tagged AABB view per tick (player + all `zc-entities`
   kinds; class: Living / Item / Falling / Other) and passes it
   into behaviour; behaviour stays dependency-clean and
   replay-deterministic. Activation evaluated where entities move
   (spatial lookup by intersected cell, not scan-all-plates)
   `[design: exact call site in root tick order]`. Predicate per
   plate kind; oak = any class.
3. **Registry**: append 2 states (`powered` false default / true),
   `NonFull`, no collision, opacity 0, explicit props arm as in
   §2 (never via the `_planks` arm). Family descriptor stub with
   all 16 kinds' data so siblings are rows, not redesigns.
4. **Behaviour**: contact → powered + schedule recheck +20;
   recheck re-tests presence (hold set), releases or reschedules;
   neighbour wakeups on every flip via existing reactive-neighbour
   path; support-loss pop with drop; fluid immunity.
5. **Placement** (`zc-sim`): sturdy-top-face gate (shared
   predicate), refuse otherwise; snap-to-floor optional first
   cut, labelled.
6. **Meshing/physics**: single shared extents definition for the
   plate box (kill duplication for this shape), powered-height
   switch, oak-planks tile with cropped UVs `[verify crop vs
   stretch — stretch observable at 14/16]`.
7. **Items**: `fuel_block` item stack 64, recipe 2×
   `zc:oak_planks` → 1, `needs_table: false`, species-exact.
8. **Tests**: item-drop trigger (oak yes / stone no — the family
   discriminator), falling-block trigger, release timing phase,
   strong-below vs weak-side matrix, support pop, fluid dam,
   piston pop drop, non-flammability, fuel 300, recipe
   species-exactness (spruce planks must not craft oak plate).

## 5. Deferred, with reasons

- Other 15 plates: same wave if descriptor lands, else immediate
  follow; weighted pair additionally needs analog emission from
  step 1 and 10-tick recheck.
- Arrows/orbs/bobbers/carts/boats/armor stands/item frames:
  entities absent; predicate classes reserved in the seam.
- Click audio (wooden vs stone pitch), generation in villages /
  trial chambers, `wall_post_override`: no audio/structures/
  fences yet.
- Bamboo map colour 18 vs 22: resolve with planks before either
  earns `--`.

## 6. Owner questions

1. Land oak alone, stone+oak (both predicates proven), or the
   full 16-plate family in one wave? Recommended: family —
   seam/emission cost paid once, variants are descriptor rows;
   minimum meaningful slice is stone+oak together, since oak's
   item-drop trigger is the predicate discriminator.
2. Presence seam shape: root-built class-tagged AABB slice per
   tick (recommended, replay-deterministic) vs behaviour polling
   an entity-store trait?
3. `--` criteria: recommended held until sensing (incl. item-drop
   trigger) + emission matrix + support pop + release timing are
   pin-tested and Marwan steps on / drops an item on one in game.
