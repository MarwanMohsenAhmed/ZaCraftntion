# Tall Dry Grass — deep analysis

Block: `minecraft:tall_dry_grass`. ZaCraftntion: **absent
entirely** — no state, item, tile, or behaviour arm names it
(`grep tall_dry_grass crates/` is empty; only
`docs/blocks/BLOCK-LIST.md` lists it, unmarked). Allocation
needed, counts only, no ids claimed: **1 state / 1 item /
1 tile**. Faithful tile verified present in both local clones
as a **single** `tall_dry_grass.png` (f32 32×32 RGBA, f64
64×64, single frame — not an animated strip, no cropping;
there is no `tall_dry_grass_bottom/top` pair, unlike
`tall_grass_bottom/top` and `large_fern_bottom/top`).

## 0. The premise correction (read first)

**Tall dry grass is NOT a two-block plant.** Despite the name,
it has **no `half=lower/upper` property, occupies one cell,
and needs no double-plant machinery** — Wiki, verbatim in
substance: "Unlike other tall variants of foliage, this block
is only one-block tall." It is the fuller-grown form of
`short_dry_grass` (which already landed here), added in Java
1.21.5 (Spring to Life). Any brief that budgets 2 states, a
partner-cleanup path, atomic two-cell placement, or
bottom/top tiles for this block is cloning `tall_grass` /
`large_fern` onto the one "tall" plant Mojang deliberately
made single-height. The double-plant machinery remains
needed for `tall_grass` and `large_fern` themselves — this
block must not be used as its proving case, and must not be
held hostage to it.

## 1. Minecraft spec (Wiki semantics; dump pull still owed)

- **Identity**: dry-land decoration, the tall variant of dry
  grass; looks like a fuller `short_dry_grass`. Renewable.
  Not craftable, not smeltable, no recipe consumes it.
- **1 state, no properties** — no `half`, no `waterlogged`
  (Java; Bedrock snowlogging is explicitly not to clone).
  Dump row (block/state numbers, `filterLight`) still to pull
  `[verify]`; everything below is Wiki-sourced.
- **Static row**: hardness **0.0**, blast resistance **0.0**,
  stack 64, emission 0, transparent, no collision,
  flammable, catches fire from lava (ignite/burn odds
  60/100 as landed for `short_dry_grass` `[verify]` against
  the fire table), drops nothing by default (see loot).
- **Shape**: cross plant (two diagonal quads), **randomly
  offset in XZ within its cell** (since 25w09a, shared with
  short dry grass) — a per-position deterministic offset,
  not a state. Outline box is a plant box smaller than the
  cell `[verify]` exact extents against the Mojang model /
  vegetation shape before pinning; do not clone the
  disproportionately large two-block-plant hitbox of
  `tall_grass`/`large_fern`.
- **Map colour**: **18 COLOR_YELLOW** — same as our landed
  `short_dry_grass` arm. Not 7 PLANT (that is
  `tall_grass`/`large_fern`/`short_grass`/`fern`).
- **Tint: none.** The texture is pre-coloured straw
  (measured Faithful mean RGB ≈ (193,166,116) @32x,
  (193,167,117) @64x — nowhere near greyscale). It must
  **not** join the `SHORT_GRASS | FERN → TintChannel::Grass`
  arm; biome-tinting it would double-colour it. This is the
  exact inverse of the fern trap.
- **Sound**: generic `grass` sound type (break/place pitch
  0.8, hit 0.25/0.5, step 0.15, fall 0.5/0.75) **plus** a
  unique ambient: `block.dry_grass.ambient` (wind howling)
  plays randomly when the plant stands on sand, red sand, or
  any terracotta with at least one more corresponding block
  underneath (shared with short dry grass, since 1.21.6).
  Note-block instrument: default harp.
- **Tags**: `replaceable`, `replaceable_by_trees`,
  `replaceable_by_mushrooms`. Notably **not**
  `enchantment_power_transmitter` (unlike tall grass/fern)
  `[verify]` tag list on dump pull.
- **Harvest / drops**: broken instantly (0.05 s, 1 tick) by
  hand or any tool; shears are nominally quickest but
  unobservable at hardness 0. **Shears or any Silk Touch
  tool → drops itself (1). Anything else → drops nothing.**
  No wheat-seed roll (that is `tall_grass`/`large_fern`/
  `short_grass`/`fern` — the single most likely clone error
  here), no sticks (that is `dead_bush`), Fortune irrelevant.
  Replacement by placing a block into it is lootless;
  support-loss pop / fluid wash / piston destroy roll the
  normal loot, which without shears is nothing anyway
  `[verify]` pop-loot path on loot-table pull.
- **Support / placement**: the dead-bush/dry-vegetation soil
  set — dirt family (grass block, dirt, coarse dirt, podzol,
  mycelium, rooted dirt, mud, moss, pale moss, farmland
  `[verify]` exact membership) **plus sand, red sand,
  suspicious sand `[verify]`, and terracotta of every
  colour**. Unsupported placement is refused, not
  placed-then-popped. Not waterloggable; flowing water
  destroys it. Push reaction destroy.
- **Generation**: frequent in **deserts and all badlands
  variants**, on sand/terracotta. Exact patch densities /
  configured-feature data `[verify]` by Mojang pull — do not
  invent scatter rates. (Abandoned camps are documented for
  short dry grass; tall there is `[verify]`.)
- **Bone meal (both directions, no double-plant)**:
  bone meal on `short_dry_grass` → becomes `tall_dry_grass`
  in place (single-cell swap, no cell above needed — unlike
  short grass → tall grass). Bone meal on `tall_dry_grass`
  → places a `short_dry_grass` on a neighbouring block if
  possible `[verify]` neighbour choice/refusal rules. This
  pair is the renewability loop.
- **Trading**: wandering trader may sell 1 for 1 emerald
  (6% offer chance, 12 in stock). Bedrock trader-death drop
  is not to clone.
- **Uses**: furnace fuel **100 ticks** (5 s, smelts half an
  item — same as dead bush/short dry grass); composter
  **30%** (not tall grass 50% / large fern 65%); sheep eat
  it and regrow wool (babies graze 20× more often, mature
  1 min faster). No flower-pot form `[verify]`.

### Clone traps vs `tall_grass` / `large_fern` (summary)

| Aspect | tall_dry_grass | tall_grass / large_fern |
|---|---|---|
| Height / states | 1 cell, 1 state, no `half` | 2 cells, `half=lower/upper` |
| Tiles | 1 (`tall_dry_grass`) | 2 (bottom + top) |
| Normal-break loot | nothing | 12.5% wheat seeds, Fortune-scaled |
| Shears loot | itself ×1 | 2× short grass / 2× fern |
| Item survival source | shears on the block itself | chest loot only |
| Map colour | 18 COLOR_YELLOW | 7 PLANT |
| Tint | none (pre-coloured) | biome grass tint |
| Support | dirt family + sand + terracotta | dirt family only |
| Bone meal from short form | in-place swap, no headroom | needs replaceable cell above |
| Compost | 30% | 50% / 65% |
| Fuel | 100 ticks | not fuel `[verify]` |

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:tall_dry_grass` in
  `crates/zc-registry/src/builtin.rs`, `crates/zc-items`,
  `crates/zc-meshing` tiles, `zc-render` pack list, behaviour,
  or terrain. `tall_grass` and `large_fern` are likewise
  absent — there is **no tall-plant machinery at all**
  (`grep DoublePlant|double_plant|half` over `crates/` finds
  only slab halves and unrelated uses) — which, per §0, does
  **not** block this block.
- **Nearest relative, already landed**: `short_dry_grass`
  (Cross shape via `sapling_def`, opacity 0, no collision,
  hardness 0; props arm shared with
  short_grass/fern/dead_bush/bush: blast 0, map **18** split
  out for it, Grass sound, ignite 60 / burn 100, push
  Destroy, replaceable, `drop = None`; tile in both Faithful
  packs; stack-64 `block_item`). Tall dry grass is a
  near-verbatim sibling row — the cheapest correct landing
  in the whole plant family. Two inherited defects ride
  along and must not be copied silently:
  - **Loot**: short dry grass has no loot arm, so
    `resolve_loot` falls through to `drop = None` → always
    nothing, even though Minecraft pays itself to
    shears/Silk Touch. There is **no shears item and no
    Silk Touch context** anywhere (`ToolTag::Shears` exists
    as a tag only), so the self-drop is currently
    unrepresentable, not merely unwired — same gap as fern.
  - **Fuel**: short dry grass is a plain `block_item`, not
    `fuel_block(..., 100)` — its 100-tick fuel value (and
    dead bush's correct 100) shows the omission. Tall dry
    grass must land as fuel, and short should be fixed in
    the same wave.
- **Ground-plant machinery is range-based and will miss an
  appended row**: `is_ground_plant` is the contiguous range
  621..=642, and the "dry" sandy exception is hardcoded as
  state ids `623 | 625` (dead bush | short dry grass) in
  **both** `crates/zc-sim/src/interaction.rs` (`try_place`
  placement gate) and `crates/zc-behavior/src/lib.rs`
  (`step_ground_plant` support pop). Appending tall dry
  grass at the registry tail without extending these three
  sites yields a plant that places floating, never pops,
  and is refused on sand — three silent wrongs. The durable
  fix is a named predicate (e.g. `is_dry_vegetation`) shared
  by sim + behaviour instead of a third hardcoded id.
- **Terracotta support is missing for the whole dry
  family**: the sandy exception covers only sand / red sand;
  plain + 16 dyed terracotta states exist in the registry
  but no plant accepts them, so even landed short dry grass
  / dead bush pop off badlands terracotta today. Tall dry
  grass's home biome surface is exactly terracotta — landing
  it without this fix makes its generation surface
  uninhabitable.
- **Placement gate exists** (ground plants refused without
  soil, dry exception for sand) and support pop exists —
  both reusable as-is once the predicates above include the
  new row. Pop currently drops nothing except dead bush's
  stick; for tall dry grass that coincidentally matches the
  no-shears loot, but the shears case must not be faked.
- **Meshing**: `BlockShape::Cross` cross-quad rendering
  exists; **random XZ offset does not** (no offset anywhere
  in meshing — short dry grass renders centred today too).
  Tint routing defaults to `TintChannel::None`, which is
  correct here by doing nothing.
- **Absent systems**: shears item + held-tool/enchantment
  loot context, bone-meal use-on-block (item exists as a
  material + 9→block recipe only; no use seam), composter +
  compost-chance field for plants (only leaves species carry
  a `compost` field), wandering trader / trading, sheep /
  grazing, ambient-sound system (`dry_grass` wind has
  nowhere to live), vegetation scatter in terrain (Desert
  biome exists and surfaces sand; no badlands biome, no
  scatter of any plant), fire engine (60/100 is data only),
  fluid wash-away loot, piston-destroy loot.
- **Tests**: zero tests name short dry grass, so the sibling
  template itself is unpinned; a tall-dry row cloned from it
  inherits that exposure.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 1, no properties | 0 | absent; **not** 2, no `half` |
| Item/tile | stack 64, 1 Faithful tile, no tint | none | absent; tile verified both packs |
| Hardness/blast/map/sound | 0 / 0 / 18 / grass + ambient | sibling arm has all but ambient | row data trivial |
| Shape | cross + random XZ offset | cross, centred | offset shared with short dry |
| Loot | shears/Silk → itself; else nothing | no shears/Silk context; sibling drops always nothing | shared loot-context gap |
| Support | dirt family + sand + all terracotta | dirt + sand/red sand only; range/id-hardcoded predicates | terracotta + predicate refactor |
| Fuel/compost | 100 ticks / 30% | sibling not fuel; no plant compost field | XS data + composter later |
| Bone meal | short→tall swap; tall→neighbour short | item only, no use seam | shared use-on-block seam |
| Generation | desert + badlands, frequent | Desert biome, no scatter, no badlands | terrain wave; densities `[verify]` |
| Trader/sheep/ambient | 6% trade; grazing; wind sound | none | per-system deferrals |

## 4. Plan (dependency-ordered)

1. **XS row** (creative/`/give`-reachable, labelled):
   1 state via the short-dry template (`sapling_def` Cross,
   hardness 0), join the shared props arm with map 18,
   Grass sound, 60/100, push Destroy, replaceable,
   `drop = None`; 1 tile from the verified Faithful PNG in
   both packs, **no tint arm**; item as
   `fuel_block(..., 100)` and fix short dry grass to fuel
   in the same commit. Replace the `623 | 625` hardcodes
   and the `is_ground_plant` range dependence with a named
   dry-vegetation predicate covering dead bush + short +
   tall dry grass, and extend support to plain + dyed
   terracotta (fixes the landed siblings too). Pin tests:
   map == 18, tint == None, tile mean-RGB not greyscale,
   placement refused on stone, accepted on sand/red
   sand/terracotta/dirt, pop on support loss, loot nothing
   by hand, fuel == 100, and a regression pin that the row
   is **one** state with no partner cell.
2. **Shears + loot context** (shared with fern/short
   grass/leaves/cobweb): shears item, held-tool +
   Silk Touch context into `resolve_loot`; dry grass
   (short + tall) self-drop arm lands then — until then the
   always-nothing loot is a recorded deviation, not parity.
3. **Bone-meal use seam**: use-on-block interaction;
   short→tall in-place swap and tall→neighbour-short
   placement (neighbour rules `[verify]` first). No
   headroom check — pin that explicitly against the
   tall-grass behaviour.
4. **Random XZ offset** in meshing for offset plants
   (short + tall dry grass first), deterministic per
   position; outline extents `[verify]`-pinned in the same
   wave if the shape table is touched.
5. **Generation**: desert scatter first (biome + sand
   surface exist), badlands biome + terracotta scatter
   later; densities from Mojang configured-feature data,
   never invented. Ambient wind sound, composter 30%,
   wandering-trader trade, and sheep grazing land with
   their respective systems.

## 5. Owner questions

- Land the XS row now (creative-only until shears/generation,
  purpur/quartz precedent), or hold for the shears wave so it
  is survival-obtainable on arrival? Recommend landing —
  it also fixes short dry grass fuel + terracotta support.
- Predicate refactor (`is_dry_vegetation`) in the same wave,
  or minimal third hardcoded id now and refactor later?
  Recommend refactor; three hardcoded sites already drift.
- `--` criteria: recommended held until shears self-drop +
  bone-meal loop + desert generation exist; ambient sound /
  trader / sheep as recorded deferrals. Never `--` on the
  inert row alone, and never via double-plant machinery
  this block does not have.
