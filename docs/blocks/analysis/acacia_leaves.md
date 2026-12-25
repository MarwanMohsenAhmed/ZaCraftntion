# acacia_leaves — deep analysis and exact-parity plan

Status: studied; row landed in the leaves-family wave at HEAD `ed55759`.
Java Edition is the target unless stated. Sources: PrismarineJS
minecraft-data 26.1 `blocks.json`/`tints.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Acacia Leaves" /
"Leaves" (accessed 2026-12-25), `docs/blocks/analysis/oak_leaves.md`
(shared leaves semantics), and the current ZaCraftntion code cited inline.
No ids are claimed here; 398–425 already exist.

## 0. Verdict in one paragraph

The landed row is correct on every acacia-specific value the brief asked
to verify: **loot** is 1 acacia sapling at 5% (1/20) plus an independent
1–2 sticks at 2% (1/50), never an apple; **map colour** is **7 PLANT**;
**tint** is biome foliage tint (acacia is *not* a fixed-colour species
like spruce/birch, and not untinted like cherry/pale), with inventory
colour `#48B518`. All 28 states exist (398–425), distance maintenance,
decay, persistent placement and decay loot are species-generic, and the
Faithful tile is bundled in both packs and correctly left tint-enabled.
What is missing is everything around the row: no savanna biome, no
acacia tree placer (worldgen or sapling-grown), no shears/Silk Touch so
the leaf item itself is survival-unobtainable, no Fortune, no
per-biome tint value (a single plains green is used everywhere, so
acacia in its home savanna renders the wrong shade), no waterlogging
mechanics behind the `w` states, and no acacia-specific tests. `--`
should wait for at least the survival source loop or be granted under
the same family-criteria decision as the other leaves species — owner
call, §6.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:acacia_leaves`, block + item, stack 64 | dump id 92 + Wiki |
| Hardness / blast resistance | 0.2 / 0.2 | dump (`hardness`/`resistance`) + Wiki |
| Light | emission 0, `filterLight = 1` (partial; diffuses sky light, one level per layer) | dump |
| Shape / collision | full cube despite visual holes | dump `boundingBox: block` |
| Tool | `mineable/hoe`; no tool required for chance drops; leaf item only via shears or Silk Touch | dump material + Wiki |
| Map colour | **7 PLANT** (JE; Bedrock shows foliage tint instead — do not import) | Wiki infobox |
| Flammable | ignite odds 30, burn odds 60; catches fire from lava; burned leaves drop nothing | Wiki (shared leaves values) |
| Push reaction | DESTROY (piston destroys, sticky/slime/honey do not drag) | Wiki |
| Compost | 30% chance to raise compost level | Wiki |
| Tags | `leaves`, `mineable/hoe`, `lava_pool_stone_cannot_replace` | Wiki data values |
| Renewable | yes (acacia trees) | Wiki |

### 1.2 Block states — 28

`distance` 1–7 × `persistent` × `waterlogged` (dump states 364–391,
default 391 = distance 7, persistent false, waterlogged false).
Semantics are the shared leaves rules from `oak_leaves.md` §1.2–1.4:
distance is taxicab distance to the nearest `prevents_nearby_leaf_decay`
block (logs/wood any species, stripped or not; bamboo excluded), capped
at 7, recomputed 1 tick after a neighbour change and propagating one
leaf-step per tick; random tick decays only `distance=7 &&
persistent=false`; player-placed leaves are persistent; waterlogged
leaves hold a contained source that does not flow out in JE and remains
behind when the leaf is removed. Nothing about distance/decay is
acacia-specific — an acacia leaf is anchored by an oak log exactly as
by an acacia log, and distance propagates through other species' leaves.

### 1.3 Drops — verified

Without shears/Silk Touch, two **independent** rolls (both can succeed
on one leaf); the same table applies to natural decay and to
piston-destroyed leaves. **No apple** — that roll is oak (and, per some
sources, dark oak [verify]) only; acacia must never inherit it.

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 acacia sapling | **5% (1/20)** | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | **2% (1/50)** | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |

(Wiki "Acacia Leaves" drop table; dump lists `drops: []` because the
table is conditional.) With shears or Silk Touch the leaf block item
itself drops instead, and the chance rolls do not run. Explosion
destruction rolls the table subject to JE explosion drop-decay
(1/power). Breaking speed: hand 0.3 s, hoes by tier, shears fastest,
swords efficient on leaves (shared leaves values, `oak_leaves.md` §1.5).

### 1.4 Tint — verified

Acacia leaves are **biome-tinted**: the texture is greyscale and
multiplied by the foliage colormap colour at the block's position,
blended across biome borders. This is the trap row of the family:
spruce/birch are fixed-colour, cherry/pale/azalea are untinted, but
oak/jungle/**acacia**/dark oak/mangrove take the biome foliage colour.
In its home savanna that colour is a dry olive-green, visibly different
from plains `#77AB2F`; in a cold biome the same canopy goes blue-green,
and a tree straddling a biome border shows both shades leaf by leaf.
Inventory icon tint is fixed `#48B518` (shared with oak/jungle/dark
oak). Map colour stays 7 PLANT regardless of biome (JE).

### 1.5 Natural generation / source chain

Acacia leaves generate only on acacia trees in savanna, savanna plateau
and windswept savanna, plus as part of savanna abandoned camps, and on
trees grown from acacia saplings (single-sapling grower, leaning/forking
trunk with flat-top canopy — placer shape is acacia-specific, see
`acacia_sapling.md`). Two acacia saplings also generate in front of each
savanna village library. There is no other survival source: the leaf
item needs shears/Silk Touch on a generated/grown leaf, and saplings
come from these leaves at 5%.

### 1.6 Interactions summary

Shared leaves behaviour (`oak_leaves.md` §1.7): piston DESTROY with loot
rolls, waterlogged leaves leave water; fire 30/60, lava-ignitable, no
drops when burned; not a redstone conductor, distance changes are
observer-detectable (leafstone); falling-leaf particles occasionally
spawn underneath (cosmetic); leaves smelt to leaf litter in current
versions and are not fuel; compost 30%. No acacia-specific interaction
exists beyond the sapling species in the loot table and the tree shape
that generates the canopy.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | 28 states 398–425, keys `zc:acacia_leaves/d{d}.p{p}.w{w}`, `leaves_def` (opacity 1, Cutout, FullCube, collision, hardness 0.2, `ToolTag::Hoe`) at `crates/zc-registry/src/builtin.rs:1719`. Item state `ACACIA_LEAVES` = 422 (d7 p0 w0). |
| Descriptor | `LEAVES_SPECIES` row: base 398, sapling `zc:acacia_sapling`, denom 20, `tinted: true`, `map_color: 7` (`builtin.rs:739`). All three brief values correct. Note the descriptor `map_color` is currently decorative — props come from the `_leaves` prefix arm (`builtin.rs:2135`) which hardcodes 7 except cherry 20; the two agree for acacia but can drift (same duplication class as the log props arms). |
| Props | blast 0.2, map 7, Leaves sound, ignite/burn 30/60, random_tick, push Destroy, spawn_surface false, drop None (loot table) — all exact. |
| Behaviour | Species-generic `crates/zc-behavior/src/leaves.rs`: distance recompute through any leaves, anchor `is_log` (bamboo excluded via `in_logs_tag`), 1-tick propagation, random-tick decay d7 non-persistent with stale-distance guard. Decay loot resolved by the composition root from the edit. |
| Placement | Player-placed leaves stamped persistent, species preserved (`crates/zc-sim/src/interaction.rs:132`). Creative inventory shows one acacia entry (422), variants hidden (`crates/zc-ui/src/state.rs:203`). |
| Loot | Generic leaves arm in `resolve_loot` (`crates/zc-items/src/lib.rs:531`): sapling 1/20 acacia, sticks 1/50 count 1–2, apple gated to `zc:oak_leaves` prefix only. Independent rolls, decay uses the same path. Exact at Fortune 0. |
| Item | `zc:acacia_leaves` block item exists (`zc-items/src/lib.rs:339`), stack 64 via default. No compost field on `ItemDef`. |
| Meshing/tint | Tile 124 all faces, `LEAVES_TILES[4]`, `leaves_tinted` → `TintChannel::Foliage` (`crates/zc-meshing/src/tiles.rs:547`). Faithful 32x/64x `acacia_leaves.png` bundled, not disabled in `[tint]` (only `grass_side = false`), so tint applies. Measured greyscale as expected: 32x mean opaque RGB ≈ (150.9, 150.2, 150.2), 573/1024 opaque. Shader foliage colour is one fixed plains `#77AB2F` (`crates/zc-render/src/shader.wgsl:76`) — no per-biome value, no border blending, no inventory `#48B518`. |
| Source chain | **Absent.** No savanna biome in `zc-terrain` (Ocean/Plains/Forest/Desert/RockyHills), no acacia tree in worldgen, acacia sapling stalls at stage 1 (growth is oak-only), no abandoned camps. Acacia leaves are creative/`/give`-only today; the 5% sapling loop cannot start in survival. |
| Shears/Silk/Fortune | None exist. The leaf item is survival-unobtainable; loot is Fortune-0 only; sword efficiency on leaves unmodelled (tool speed applies only on tag match, `break_ticks`). |
| Waterlogging | `w1` states exist and preserve through distance updates, but no mechanic sets them: placing into water does not waterlog, decay/break of a `w1` leaf leaves air not water (recorded deviation in `leaves.rs`), no contained-source flow/hydration rules. |
| Fire/compost/particles | Flammability data landed, no fire engine; no composter; no falling-leaf particles; no Fast-graphics opaque mode (Fancy cutout always). |
| Tests | No test names acacia leaves. Generic coverage only: key-resolution guard (item exists), oak leaves behaviour tests. Map 7, tint flag, loot denom/no-apple, tile index and decay species-preservation are unpinned for acacia. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Survival source | savanna acacia trees + camps; sapling-grown trees | no savanna, no placer, sapling stalls stage 1; creative-only | **H** |
| 2 | Leaf item obtainment | shears / Silk Touch drops the leaf block | neither exists; item unobtainable in survival | **H** |
| 3 | Biome tint value | foliage colormap per position (savanna olive ≠ plains), border blending | fixed plains `#77AB2F` everywhere | M (H once savanna exists) |
| 4 | Fortune loot | sapling to 10%, sticks to 3.33% at III | Fortune-0 table only | M |
| 5 | Waterlogging mechanics | contained source, no JE outflow, left behind on removal, hydrates | states exist, never set, decay to air | M |
| 6 | Inventory tint | fixed `#48B518` | no inventory tint channel | L |
| 7 | Sword/shears break speed | shears fastest, swords efficient | hoe tag speed only | L |
| 8 | Fire / compost / particles / Fast mode | 30/60 burn no drops; compost 30%; falling leaves; opaque Fast option | data only / absent / absent / Fancy only | M/L |
| 9 | Descriptor vs props map colour | one authority | `LEAVES_SPECIES.map_color` duplicated by prefix arm, unasserted | L (drift risk) |
| 10 | Loot / map / tint flag / states / decay | 5% + 2%, no apple, map 7, tinted, 28 states | ✓ exact | — |
| 11 | Hardness/blast/opacity/shape/push | 0.2/0.2, filter 1, full cube, DESTROY | ✓ exact | — |

## 4. Parity plan

Dependency order; steps 1–2 are shared systems, step 3 is the
acacia-specific content, step 4 pins the row.

1. **Per-biome tint (shared, render/meshing).** Per-vertex RGB tint +
   biome foliage provider (colormap temperature/humidity + exception
   biomes from `tints.json`), border blending, inventory fixed tints
   (`#48B518` acacia). Until this lands, acacia renders plains-green
   even in a future savanna — the one place the current fixed colour is
   wrong *for this block specifically*, since savanna is its home.
2. **Shears + enchantment context (shared, items).** Shears item (fast
   on leaves, drops leaf block, suppresses chance rolls), Silk Touch
   same suppression, Fortune denominators from §1.3 (sapling
   20/16/12/10, sticks 50/45/40/30), sword efficiency. Loot arm gains
   held-tool/enchantment input; decay/piston paths stay Fortune 0.
3. **Savanna + acacia placer (terrain/behavior).** Savanna biome
   family, acacia tree feature (leaning/forking trunk, flat canopy —
   shape data from Mojang configured features, do not guess), sapling
   grower wired to the same placer (Single), abandoned-camp leaves
   with structures later. This closes the survival loop:
   leaves → 5% sapling → tree → leaves.
4. **Pin the row (tests, XS).** Descriptor/props agreement for all
   leaves species (map colour, tint flag); acacia loot with seeded RNG
   (sapling hit at bound 20, sticks at 50, apple never across seeds);
   decay preserves species (acacia d7 non-persistent decays, loot is
   acacia sapling); distance through mixed-species canopy; tile 124 +
   Foliage channel for 398 and 425; placed acacia leaf is persistent.
   The no-apple assertion is the acacia-specific pin — it catches an
   oak-loot clone, the same failure class as the missing-item bug.
5. **Waterlogging convention (shared).** Decide the contained-source
   model once for all `w` states (leaves, roots, propagule, slabs):
   place-into-source sets `w1`, removal leaves source, JE no-outflow
   for leaves, hydration/concrete rules. Acacia needs nothing beyond
   the shared rule.

Explicitly not acacia work: fire engine, composter, leaf-litter
smelting, falling-leaf particles, Fast graphics — shared deferrals
recorded in `oak_leaves.md`.

## 5. Architecture notes

- The descriptor pattern is right and acacia proves the tint axis:
  `tinted: bool` separates acacia (biome) from spruce/birch (fixed) and
  cherry/pale (none), but a bool cannot express the inventory colour or
  a fixed-colour value; when per-biome tint lands, widen to a tint-mode
  enum (`Biome { inventory: u32 } | Fixed(u32) | None`) rather than
  adding parallel fields.
- `LEAVES_SPECIES.map_color` should become the single authority (props
  arm reads it by species lookup) or be deleted; today it is a second,
  unasserted copy — the exact drift shape that hid the `map_wood`
  errors. Same for the loot denominators, which *are* consumed from
  the descriptor and therefore safe.
- Loot species lookup is by key prefix (`zc:{name}_leaves`) with a
  `format!` allocation per break; fine now, but a state→species index
  (`leaves_species_index` on the def's state id) is the clean path once
  `resolve_loot` receives the state id. Prefix matching must never be
  widened to `zc:acacia` — it would swallow log/planks/sapling keys
  (the sapling-arm capture trap recorded in the log analyses).

## 6. Owner questions

1. `--` for leaves species at family criteria (row + decay + loot
   exact) with source loop/shears/tint-value as recorded deferrals, or
   hold all nine until savanna/placers/shears land? Recommend deciding
   once for the whole leaves family, not per species.
2. Per-biome tint before or after savanna? Acacia is the species that
   makes the ordering visible: savanna-first ships olive-canopy trees
   rendered plains-green.
3. Accept Wiki map 7 / loot table as final, or fold leaves into the
   Mojang data-generator verification pass with the log map colours?
   (Dump confirms states/hardness/filter; map/loot/tint are Wiki.)
