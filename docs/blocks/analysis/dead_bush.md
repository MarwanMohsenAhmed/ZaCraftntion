# dead_bush — deep analysis and exact-parity plan

Block: `minecraft:dead_bush` → ZaCraftntion `zc:dead_bush`,
state **623**, tile **161**. Analysed at HEAD `c76ee01` (registry
643 states, tiles 181/256; landed wave 21, `d7f9506`). Concurrent
uncommitted parent work in the tree (bookshelf/bricks tiles and
edits) is not counted as landed here.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items read directly), Minecraft Wiki `Dead Bush` (loot,
support list, generation, map colour, fuel, compost, ambient
sounds). Conflict order: official > structured dump > Wiki. The
dump has no map colours, flammability, support tags, fuel, or
loot probabilities, so those are Wiki-sourced.

## 0. Verdict in one paragraph

The mined-loot identity is exact — **0–2 sticks uniform** (mean
1), Fortune correctly has no effect — and the support-pop
predicate is correct for every support block that exists in the
tree today (dirt family + mud/muddy roots + sand/red sand). But
three data fields are wrong and the survival loop is open.
**(1) Map colour is 34, Minecraft's is 13 WOOD** — a brown-clone
value in the shared five-plant props arm, wrong on every map,
same underivable-constant class as `map_wood`/lapis 27→32.
**(2) Fuel is 0, Minecraft's is 100 ticks** (smelts 0.5 items) —
the item row is a plain `block_item`, the same omission class
the note-block analysis caught. **(3) No shears item exists**, so
the dead bush item is survival-unobtainable: shears are the only
way it drops itself, and the loot arm ignores `held` entirely.
Around that: placement has no support gate (places on stone,
pops a tick later dropping a **deterministic 1 stick** instead
of the 0–2 roll), terrain generates none (desert biome exists
but emits no vegetation; badlands/swamp/old-growth taiga biomes
don't exist), and its two famous negatives — **cannot be
composted** and **cannot be bone-mealed/spread** (renewable:
No) — are currently correct only by absence of those systems
and must be pinned before either system sweeps it in with the
other plants. `--` after map + fuel + placement gate + pop-loot
roll + pin tests at family criteria, with shears/generation as
recorded loop deferrals — or held until shears + desert scatter
make the item obtainable (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified: block id 132, single state (26.1 state 2250,
1.21.11 state 2050, no properties), item id 207, hardness
**0.0**, resistance **0.0**, filterLight **0**, emitLight 0,
transparent true, boundingBox `empty` (no collision), stack 64.
Loot identity in the dump is noisy: 1.21.11 lists
`drops: [946]` (stick — a possible drop, not itself); 26.1
lists `drops: [0]` (air), which encodes nothing useful. Neither
dump encodes the 0–2 range or the shears alternative, so loot
semantics below are Wiki.

Wiki infobox: renewable **No**, tool shears (quickest; any tool
breaks it), blast 0, hardness 0, not luminous, transparent,
waterloggable JE No (breaks) / BE Yes — do not import the BE
behaviour, **flammable JE Yes (60)**, catches fire from lava,
**map colour 13 WOOD** (rgb 143,119,72 — not a brown/dirt
colour; the name is the trap), note-block instrument default
harp, sound type `grass`. Breaking time 0.05 s for default and
shears alike (hardness 0, 1 tick; shears matter only through
loot). Model: cross (two diagonal quads), **untinted**
pre-coloured brown texture — no biome tint in any biome, unlike
short grass/fern/bush. Outline shape is a plant box smaller
than the full cell [verify exact extents against decompiled
shape before pinning; ours is sapling-derived].

### 1.2 Loot — the identity table

- **Broken without shears: 0–2 sticks, uniform** (mean 1).
  Never drops itself this way. Hand, axe, sword, Silk Touch —
  all the same stick roll; **shears are the only self-drop**
  [Wiki: "can only be obtained with shears"; pin the Silk
  negative explicitly when enchantments land — a generic
  silk-self-drop sweep would be wrong here, opposite of bush].
- **Fortune does not affect** the stick count or rates — an
  explicit negative, unlike leaves/short-grass seed loot. Our
  fixed `next_bounded(3)` is therefore Fortune-final, not a
  placeholder.
- **Support removed below it: same 0–2 stick roll** (not a
  guaranteed stick). This is the pop path, distinct from
  replacement.
- **Shears: drops the dead bush item itself** (1), no stick
  roll. Only survival source of the item from the block.
- **Placing a block into it destroys it with no drop**
  (replaceable), unlike support-loss popping.
- **Fluid flow** washes it away with the stick roll (JE not
  waterloggable — it breaks); **piston** push destroys it
  (push reaction destroy) with loot; **explosion** destroys
  it, loot subject to explosion decay (1/power).
- **Fuel: 100 ticks** in a furnace (smelts 0.5 items) — the
  item is fuel even though the block is a plant.
- **Cannot be composted** — "unlike most plants" (Wiki). No
  30% composter entry; a future `compost_chance` field must
  default this row to 0/none, not sweep it with short grass.
- No crafting recipe uses it. Generated loot: desert village
  house chest 1–3 at 26.6%, trail-ruins common suspicious
  gravel 1 at 2.2% (brush archaeology).

### 1.3 Support and placement

Placeable/survives on the dry-vegetation soil set (Wiki prose):
**sand, red sand, terracotta (any colour), dirt, podzol, mud,
grass block, mycelium, moss block, farmland** — and by the
underlying tag (`supports_dry_vegetation` [verify exact tag
contents against Mojang data]) presumably also coarse dirt,
rooted dirt, pale moss, and muddy mangrove roots, which the
generation list corroborates for coarse dirt. The identity
versus short grass is the **sand/red sand/terracotta**
extension: dry soils that refuse ordinary vegetation accept
dead bush. Notably not gravel, stone, soul sand, or "any solid
top face". Placement on unsupported ground is refused, not
placed-then-popped; neighbour update with support gone pops it
with the stick roll (§1.2). No light requirement, no growth,
no spread, **bone meal does nothing** (cannot be grown or
duplicated — renewable No; a bone-meal scatter sweep over
"plants" must exclude it, opposite of bush/short dry grass).
Also plantable in a **flower pot** (potted dead bush is its own
block state in JE).

### 1.4 Generation

Generates in deserts, badlands, swamps, mangrove swamps, and
old growth pine/spruce taigas including variants, on sand, red
sand, terracotta, grass, podzol, dirt, coarse dirt, and mud.
Density ratio **taiga : desert : badlands = 1 : 2 : 20** (Wiki)
— badlands is the dead-bush biome; absolute per-chunk counts
are configured-feature data, pull from Mojang, do not invent.
Also in some trial-chamber entrance rooms (next to a cactus)
and potted in desert village houses / trial chambers. This
generation is the entire survival source chain: find → shears
→ item; find → break → sticks.

### 1.5 Ambient dry sounds

On sand, red sand, or any terracotta **with at least one more
corresponding block underneath**, dead bushes occasionally
emit ambient dry sounds (`block.deadbush.idle`: rustling, wind,
insects); chance reduced by 2/3 when the block directly below
is red sand or terracotta (vs plain sand). Plays anywhere the
conditions hold, not biome-gated. No audio system exists here
yet; recorded so the support identity (sand-family, two-deep)
is not lost. Exact probability/volume/pitch are `?` on the
Wiki — [verify] against decompiled ambient code before
implementing; do not guess a rate.

## 2. Current ZaCraftntion behaviour

Landed wave 21 (`d7f9506`), state 623, tile 161, Faithful tiles
bundled both packs (measured pre-coloured brown, mean
≈(107,79,40) @32x — correctly expects no tint multiply) and
registered in both `pack.toml`s.

- **Def** (`builtin.rs` `sapling_def("zc:dead_bush")`): opacity
  0, cutout, `BlockShape::Cross`, no collision, hardness 0.0,
  tool None. Meshing emits diagonal cross quads, **no tint
  arm** → `TintChannel::None`, correct. Physics targeting box
  is the sapling-derived cross box [verify extents, §1.1].
  Break ticks: hardness 0 → 1 tick for every held item —
  matches the 0.05 s table.
- **Props arm** (shared five-plant arm with short_grass / fern /
  bush / short_dry_grass): blast 0, grass sound, ignite 60 /
  burn 100, push Destroy, spawn_surface false, replaceable
  true, drop None (loot in items engine) — all correct except
  **map_color 34 vs Minecraft 13 WOOD**. The arm splits map
  per plant (dead 34 / dry 18 / else 7) and still got dead
  bush wrong: 34 is the dirt/brown clone, the real value is
  the underivable WOOD constant. Burn odds 100 is the shared
  plant value [verify against fire table; ignite 60 is
  Wiki-confirmed].
- **Loot** (`zc-items`): `"zc:dead_bush"` →
  `next_bounded(3)` sticks, 0 → empty. **Exact** base table,
  and Fortune-final (§1.2). The arm ignores `held` — no shears
  alternative (no shears item exists; `ToolTag::Shears` exists
  registry-side with no item), so the item is unobtainable in
  survival and every break is the stick roll.
- **Item**: `block_item("zc:dead_bush", DEAD_BUSH)`, stack 64,
  creative inventory lists it, `/give` resolves — but
  `fuel_ticks: 0` vs Minecraft **100**. Fix is the existing
  `fuel_block(..., 100)` constructor, one line, same class as
  note block's 300. No compost field on `ItemDef` and no
  composter block, so "cannot compost" holds by absence —
  unpinned.
- **Support pop**: `is_ground_plant` (621..=642) wakes on
  neighbour change (delay 1, fluid priority);
  `step_ground_plant` pops when below is not
  `sapling_can_survive_on` (dirt 2, grass 3, snowy grass 124,
  coarse 170, podzol 171, snowy podzol 173, muddy roots
  310–312, mud 313) **or** the dry extension `623 | 625` on
  sand 4 / red sand 204. For landed blocks this set is
  complete and correct — terracotta (all colours), mycelium,
  moss, farmland, rooted dirt, pale moss don't exist yet and
  must join the **dry** predicate (not the shared sapling one)
  when they land. Two defects around it: the pop drops a
  **deterministic 1 stick** (`outcome.drops.push((pos,
  "zc:stick"))`, comment admits simplification) instead of
  the 0–2 roll — support-loss is currently a guaranteed-stick
  conversion, mean-identical but distribution-wrong and
  farmable deterministically; and short_dry_grass (625)
  shares the dry-sand extension, which needs its own analysis
  to confirm rather than inheriting dead bush's identity.
- **Placement**: `try_place` gates saplings on
  `sapling_supported` but has **no ground-plant gate** — dead
  bush places on stone, gravel, leaves, or floating, then
  pops a tick later with the guaranteed stick. Minecraft
  refuses the placement and keeps the item. Net exploit
  today: place-on-stone converts 1 dead bush item → exactly
  1 stick, no roll, anywhere.
- **Replacement**: replaceable=true, placing a block into it
  overwrites lootless — matches MC.
- **Fluids**: flow only enters air cells, so water is
  **blocked** by dead bush instead of washing it away with
  the stick roll. Lava same (and no lava-ignition/fire
  engine; flammability data 60/100 is landed and inert).
- **Piston**: push Destroy → destroyed to air, **no loot**
  (piston outcome has no drop channel for popped blocks).
  **Explosion**: TNT destroys it (blast 0), no loot/decay
  model.
- **Generation**: none. `zc-terrain` has a Desert biome
  (sand surface) but emits no vegetation scatter anywhere;
  badlands/swamp/mangrove-swamp/old-growth-taiga biomes don't
  exist. No flower pot block, no trial chambers/villages, no
  brush/archaeology. The block is creative/`/give`-fed; even
  the stick loot has nothing natural to break.
- **Bone meal / compost negatives**: no bone meal item, no
  use-on-block system, no composter — both negatives hold by
  absence and are recorded in §1.2/§1.3 as pins for those
  waves (dead bush is the counterexample plant for both).
- **Tests**: zero tests name dead_bush (grep of
  `crates/*/tests/` empty) — which is how map 34 and fuel 0
  shipped green.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|-----|----------|----------|
| 1 | Map colour 34 vs **13 WOOD** | Data bug, every map | XS (one arm value + pin; anti-clone pin is 13, not "brown") |
| 2 | Item fuel 0 vs **100 ticks** | Data bug | XS (`fuel_block(..., 100)`) |
| 3 | No shears item — item survival-unobtainable, loot ignores `held` | Loop blocker | S (shears item stack 1/durability 238 + held branch; shared with short grass/leaves/cobweb/wool) |
| 4 | No placement support gate — places anywhere, pops with guaranteed stick | Behaviour bug + exploit | XS (dry-soil predicate shared by placement + pop; single predicate, two callers) |
| 5 | Support pop drops deterministic 1 stick vs **0–2 roll** | Loot bug | S (loot-roll intent channel on `BehaviorOutcome`, resolved at root via `resolve_loot` — same channel short_grass pop/wash/piston needs) |
| 6 | No natural generation — desert emits no scatter; badlands/swamp/taiga biomes absent | Loop blocker | M (vegetation scatter feature + biome table; ratio 1:2:20, counts from Mojang data) |
| 7 | Support set incomplete for unlanded blocks (terracotta×17, mycelium, moss, farmland, rooted dirt, pale moss) | Deferred | join dry predicate as blocks land; terracotta is the identity soil for badlands generation |
| 8 | Fluid blocked instead of wash-away with stick roll; piston pop lootless | Behaviour | S (replaceable-cell flow + wash loot, shared plant channel) |
| 9 | Compost/bone-meal negatives unpinned — future systems may sweep it in at 30%/scatter | Drift risk | pin now in those waves' specs: compost none, bone meal no-op (renewable No) |
| 10 | Ambient dry sounds (sand-family, two-deep, red/terracotta −2/3) absent; rate unverified | Cosmetic/deferred | with audio system; [verify] probability first |
| 11 | Flower pot form, chest/archaeology loot, fire spread, explosion decay | Deferred consumers | each with its system |
| 12 | Zero tests name the block | Drift risk | pin list §4 |

## 4. Plan (dependency order)

1. **XS data pass** (one commit, no new systems): map 34 → 13;
   item row → `fuel_block("zc:dead_bush", DEAD_BUSH, 100)`.
   Pin tests: map == 13 (anti-clone: not 34, not 7 PLANT);
   fuel == 100; loot bound is 3 with forced-RNG 0/1/2 →
   0/1/2 sticks (anti-clone pin against leaves' 20 / grass's
   8); tint channel == None; replaceable overwrite lootless.
2. **Dry-soil predicate + placement gate**: extract
   `dead_bush_can_survive_on` (or a dry-vegetation predicate
   shared with short/tall dry grass once their analyses
   confirm the same tag) = sapling soil set + sand/red sand
   today, terracotta/mycelium/moss/farmland/rooted/pale-moss
   joining as they land. `try_place` refuses unsupported
   ground plants using the **same** predicate the pop check
   uses — placement and survival must never disagree, and
   the dry extension must not leak into saplings/short grass
   (sand refuses those: negative pin). Placement pins:
   sand/red sand/dirt/coarse/podzol/grass/mud accepted;
   stone/gravel/leaves/floating refused, item kept.
3. **Pop/wash/piston loot channel**: `BehaviorOutcome` gains
   a loot-roll intent (pos + state) resolved by the
   composition root through `resolve_loot`, replacing the
   deterministic stick. Consumers: support pop, fluid
   wash-away (flow into replaceable plant cells), piston
   pop. Negative pins: block-replacement stays lootless;
   pop distribution is 0–2 (forced-RNG through the channel),
   never guaranteed 1.
4. **Shears**: item (stack 1, durability 238, `ToolTag::Shears`
   already exists), loot arm branches on held shears → self
   item, no stick roll, tool damage on break. Design the
   held-tool loot branch once for dead bush / short grass /
   fern / leaves / cobweb / wool; pin the Silk negative here
   (silk ≠ shears for dead bush) in the enchantment spec.
5. **Desert scatter generation**: vegetation feature in
   terrain (tries/spread from Mojang configured-feature data,
   not invented density), dry-soil-gated placement on desert
   sand surface first — the one source biome that exists —
   then badlands (20× weight, needs terracotta + biome),
   swamp/taiga variants as biomes land. Deterministic per
   seed like existing features.
6. **Deferred consumers**: composter with dead bush pinned
   **non-compostable** (field default must not sweep it);
   bone meal with dead bush pinned **no-op**; flower pot;
   ambient dry sounds with audio (rate [verify] first); fire
   engine (60/100 data ready, burn odds [verify]); explosion
   decay.

## 5. Owner questions

1. `--` after steps 1–4 + pins (family criteria, generation as
   recorded deferral), or held until desert scatter + shears
   make the find→shear loop playable? The row is one XS pass
   from exact, but the item currently has no survival source
   at all — holding is defensible.
2. Dry-soil predicate: dead-bush-specific now, or shared
   `supports_dry_vegetation` predicate anticipating
   short/tall dry grass (625 already shares the sand
   extension unanalysed)? Recommendation: shared predicate,
   but confirm dry-grass identity in its own analysis before
   wiring it in.
3. Accept Wiki map 13 / fuel 100 / support prose now, with
   tag contents, burn odds, outline extents, and ambient
   rate flagged for the Mojang data/decompiled pull?
   Recommendation: yes — map and fuel are infobox-exact; only
   the tag tail and cosmetics are genuinely unverified.

## 6. Uncertainty flagged, not invented

- Exact `supports_dry_vegetation` tag contents beyond Wiki
  prose (coarse/rooted/pale moss/muddy roots membership
  inferred from generation list + vegetation tag shape).
- Burn odds 100 (shared plant arm value; ignite 60 is
  Wiki-confirmed, flammability pair not split on the page).
- Silk Touch negative (Wiki "only obtained with shears"
  read as silk-excluded; pin against loot table when pulled).
- Exact outline/selection box extents; ours is sapling-derived.
- Ambient idle-sound probability/volume/pitch (`?` on Wiki);
  two-deep sand-family condition and −2/3 modifier are
  Wiki-stated.
- Generation absolute densities per biome (only the 1:2:20
  ratio asserted); configured-feature data required.
- 26.1 dump `drops: [0]` (air) vs 1.21.11 `drops: [946]`
  (stick) — dump loot encoding is not evidence either way;
  Wiki table used.
