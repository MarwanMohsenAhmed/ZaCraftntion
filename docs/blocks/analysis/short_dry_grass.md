# Short Dry Grass — deep analysis

Block: `minecraft:short_dry_grass`. ZaCraftntion: **already
landed as a cross plant** — 1 state / 1 item / 1 tile allocated
(counts only, no new allocation needed for parity). Faithful
tile verified present in both local clones
(`short_dry_grass.png`, f32 32×32 RGBA, f64 64×64, single
frame, no `.mcmeta` — not an animated strip, no cropping
needed) and already bundled in both in-tree packs. The row is
close; the gaps are the shears loot identity, fuel value,
bone-meal/tall-dry-grass partner, generation, and ambient
wind sound — not registration. Never `--` on this analysis.

## 1. Minecraft spec (Java; Wiki semantics, uncertain = [verify])

- **Identity**: one-block-tall dry foliage added in 1.21.5
  (Spring to Life), the arid counterpart of `short_grass`,
  paired with two-block `tall_dry_grass`. Renewable (bone-meal
  loop, §below), stack 64, no recipe uses or produces it.
- **1 state**: no block-state properties — no waterlogged
  (Java; it breaks in flowing water), no age, no facing.
  Bedrock snowlogging is explicitly not to clone.
- **Static row**: hardness **0.0**, blast resistance **0.0**,
  emission 0, transparent (`filterLight` 0 [verify] against
  dump), non-solid/no collision, replaceable (placing a block
  into it destroys it lootless; tags `replaceable`,
  `replaceable_by_mushrooms`, `replaceable_by_trees`),
  flammable, catches fire from lava (ignite odds 60 in the
  shared plant family [verify] exact fire-table row; burn
  odds likewise [verify]).
- **Shape/render**: cross model (two diagonal cutout quads),
  **randomly offset** within its cell since 25w09a — the
  offset is a deterministic per-position render offset, not
  a state. Outline/targeting box is a plant box smaller than
  the full cell; exact extents [verify] against the Mojang
  model/`DryVegetationBlock`-class shape before pinning.
  **No biome tint**: the texture is pre-coloured straw-yellow
  in every biome. This is the headline clone trap vs
  `short_grass`/`fern`/`bush`, whose grey-green textures are
  multiplied by the grass/foliage tint — applying
  `TintChannel::Grass` here would green it in plains and
  darken it in swamps, both wrong.
- **Map colour**: **18 COLOR_YELLOW** — not 7 PLANT
  (short_grass/fern/bush) and not 13 WOOD (dead_bush). The
  three arid/green neighbours each carry a different,
  underivable constant; none can be cloned from another.
- **Sound**: generic `grass` sound type (break/place pitch
  0.8, hit volume 0.25 pitch 0.5, step 0.15, fall 0.5/0.75)
  **plus** a dedicated ambient: on sand, red sand, or any
  terracotta with at least one more corresponding block
  underneath (two-deep substrate), it occasionally emits
  `block.dry_grass.ambient` wind-howling sounds, anywhere the
  condition holds (not biome-gated). Exact probability/
  volume/pitch [verify] against decompiled ambient code —
  do not guess a rate. Note-block instrument: default harp.
- **Harvest/drops — the identity**: breaks instantly (0.05 s,
  1 tick) by hand or any tool; shears are nominally quickest
  but hardness 0 makes that moot. **With shears, or any tool
  enchanted with Silk Touch, it drops itself (1). Otherwise
  it drops nothing at all.** No seed roll, no stick roll,
  Fortune irrelevant. Clone traps in both directions:
  `short_grass` drops wheat seeds 12.5% (Fortune-scaled)
  without shears; `dead_bush` drops 0–2 sticks without shears
  and — unlike dry grass — does **not** self-drop under Silk
  Touch, shears only. A generic "plants drop seeds/sticks"
  or "silk always self-drops" sweep gets one of the three
  wrong. Support-loss pop, fluid wash-away, piston-destroy
  (push reaction destroy) and explosion all destroy it with
  **no drop** (explosion loot decay is moot — there is no
  loot table entry to decay) [verify] pop/fluid lootlessness
  against the loot table when implementing.
- **Support/placement**: survives on the dry-vegetation soil
  set — the ordinary vegetation soils (grass block, dirt,
  coarse dirt, rooted dirt, podzol, mycelium, mud, muddy
  mangrove roots, moss, pale moss, farmland [verify] exact
  tag contents) **plus sand, red sand, suspicious sand
  [verify], and terracotta of any colour**. That sand/
  terracotta extension, shared with `dead_bush`, is the
  identity vs `short_grass`, which refuses sand. Not gravel,
  stone, soul sand, or "any solid top". Unsupported
  placement is refused; losing support pops it lootless.
  No light requirement. Not plantable in a flower pot
  [verify] (dead_bush is; do not clone that either).
- **Generation**: frequent in **deserts and all badlands
  variants**, growing on sand and terracotta; also inside
  abandoned camps. Absolute per-chunk counts/densities are
  configured-feature data — pull from Mojang data, do not
  invent a scatter rate. It does not generate in swamps or
  old-growth taigas (that is dead_bush's wider range).
- **Bone meal**: on short dry grass → converts it into
  `tall_dry_grass`; on tall dry grass → places a short dry
  grass on a neighbouring valid block if possible. This loop
  is why it is renewable, and the exact opposite of
  dead_bush (bone meal does nothing, renewable: No).
- **Sheep grazing**: sheep eat it — block removed, sheared
  sheep regrows wool; babies graze far more often and mature
  1 minute faster (shared grazing rule with short_grass).
- **Item uses**: furnace **fuel 100 ticks** (5 s, smelts 0.5
  items — same value as dead_bush); **compostable at 30%**
  (lowest tier, same as short_grass — dead_bush is the
  non-compostable exception, do not clone its negative).

## 2. Current ZaCraftntion behaviour

Snapshot of the tree as analysed (concurrent parent work in
progress; line-level details may shift, identities hold).

- **Registered**: `zc:short_dry_grass` via the shared
  `sapling_def` cross-plant constructor in
  `crates/zc-registry/src/builtin.rs` — opacity 0, cutout,
  `BlockShape::Cross`, no collision, hardness 0.0, tool None.
  Meshing emits the two diagonal cross quads; physics
  targeting uses the generic cross box (0.125–0.875 in x/z,
  full height) [verify] vs Mojang extents; **no random
  per-position offset** in the mesher yet.
- **Props arm** (shared five-plant arm with short_grass /
  fern / dead_bush / bush): blast 0, **map colour 18**
  (correct, split out per-plant), `SoundGroup::Grass`
  (correct), ignite 60 / burn 100, push Destroy,
  spawn_surface false, replaceable true, drop None. This arm
  is the right home and its per-plant map split is exactly
  the anti-clone structure §1 requires.
- **Tint**: no tint arm in `tint_for_face`
  (`crates/zc-meshing/src/tiles.rs`) → `TintChannel::None`.
  Correct — the bundled Faithful tile is pre-coloured straw.
  Pin this negative; a future "tint all cross plants" sweep
  is the regression to guard against.
- **Loot**: no `zc:short_dry_grass` arm in `resolve_loot`
  (`crates/zc-items`), props drop is None → **always drops
  nothing**. Correct for hand/ordinary tools, wrong for the
  identity case: **no shears item exists** in the tree
  (`ToolTag::Shears` exists registry-side with no item), and
  there is no Silk Touch/enchantment context, so the item is
  survival-unobtainable from the block. Same open loop as
  short_grass/dead_bush/bush — one shared shears fix closes
  all four, with per-plant loot tables (§1 traps).
- **Item**: plain `block_item`, stack 64 — but
  **fuel_ticks 0 vs Minecraft 100**. One-line fix via the
  existing `fuel_block(..., 100)` constructor (dead_bush
  already carries it; short_grass/bush need the same check).
  No compost field on `ItemDef` and no composter block, so
  the 30% compost identity is unrepresented, held by absence.
- **Support/placement**: correct for landed blocks.
  `is_ground_plant` + the dry extension (`623 | 625` in
  `zc-behavior`/`zc-sim`, i.e. dead_bush + short_dry_grass)
  allow sand/red sand on top of `sapling_can_survive_on`
  (dirt family + muddy roots + mud); placement gate refuses
  unsupported ground instead of place-then-pop; support-loss
  pop drops nothing for this block (only dead_bush pushes its
  stick). Terracotta (all colours), mycelium, moss, farmland,
  rooted dirt, pale moss don't exist yet and must join the
  **dry** predicate (not the shared sapling one) as they land
  — farmland exists for wheat but is not yet in this set
  [verify] intended.
- **Missing systems**: `tall_dry_grass` absent entirely (not
  in registry/items/tiles; only BLOCK-LIST), so the bone-meal
  conversion has no target — bone meal item exists but there
  is no use-on-block growth system. No sheep/grazing. No
  ambient-audio system for the two-deep-substrate wind sound.
  Fluids only enter air cells, so water is blocked by the
  plant instead of washing it away lootless. Piston-destroy
  and explosion already destroy it lootless, matching §1.
- **Generation**: none. `zc-terrain` has a Desert biome (sand
  surface) but emits no vegetation scatter; no badlands
  biome exists; no abandoned-camp structures. The block is
  creative/`/give`-fed today.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross tile | 1 / 64 / Faithful both packs | none |
| Hardness/blast | 0.0 / 0.0, instant | 0.0 / 0.0 | none |
| Map/sound/tint | 18 YELLOW / grass+ambient / untinted | 18 / Grass / None | ambient only |
| Shape | cross + random offset, plant outline | cross, fixed, generic box | offset + extents [verify] |
| Drops | shears/Silk → itself; else nothing | always nothing | shears item + silk context |
| Fuel/compost | 100 ticks / 30% | 0 / no system | fuel 1-line; compost shared |
| Support | dry set incl. sand/terracotta | dry set for landed blocks | join future soils to dry arm |
| Bone meal | → tall dry grass; tall → spreads short | no tall form, no use system | partner block + system |
| Generation | desert + all badlands, frequent; camps | none; no badlands biome | terrain scatter + biome |
| Grazing | sheep eat, wool regrow | no sheep | entity system |
| Fluids | washed away lootless | blocks flow | shared fluid rule |

## 4. Plan (dependency-ordered, counts only)

1. **XS data fix**: item → `fuel_block(..., 100)`; pin tests
   for map 18, no-tint, blast/hardness 0, replaceable,
   push-destroy, lootless hand-break, sand-support accept /
   stone-support refuse. No new states/items/tiles.
2. **Shears wave (shared)**: 1 shears item (+ recipe) and a
   held-tool branch in `resolve_loot` — short_dry_grass and
   bush self-drop, short_grass self-drop (no seed roll),
   dead_bush self-drop (no stick roll); Silk Touch context
   later must self-drop dry grass/bush but **not** dead_bush.
   This closes the survival-obtainability loop for all four.
3. **Tall dry grass partner**: 2 states (upper/lower) /
   1 item / 1 tile (Faithful tile verified present f32+f64,
   single frame), same dry support/loot/fuel/compost family;
   then bone-meal use-on-block: short→tall conversion and
   tall→neighbour-short placement with support checks.
4. **Generation**: desert vegetation scatter including short
   (and tall) dry grass on sand at Mojang configured-feature
   densities [verify]; badlands biome (terracotta surface)
   with its denser dry-grass/dead-bush mix; abandoned camps
   with structures. Registration-first ordering: scatter can
   land before badlands exists.
5. **Shared systems**: composter with per-item chance field
   (30% here, dead_bush pinned 0); fluid wash-away for
   replaceable plants; sheep grazing; ambient wind sound
   keyed on the two-deep sand/red-sand/terracotta substrate
   (rate [verify]); mesher random offset for cross plants
   that have it in Java [verify] which family members do.

## 5. Owner questions

- `--` criteria: recommended held until shears loot + fuel
  fix + desert generation land (survival loop closed);
  bone-meal/tall partner and ambient sound as recorded
  deferrals — or hold for the tall partner too, since the
  renewable identity is half the block?
- Random offset: implement per-position cross-plant offset
  as a shared mesher feature now, or record as cosmetic
  deferral across the plant family?
