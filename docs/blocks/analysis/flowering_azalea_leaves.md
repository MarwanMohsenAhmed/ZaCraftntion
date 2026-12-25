# flowering_azalea_leaves — deep analysis and exact-parity plan

Status: studied; block absent. Java Edition is the target unless
stated. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json`/`items.json`/`sounds.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Azalea Leaves",
"Flowering Azalea", "Leaves", "Bee"/"Bee Nest" (accessed
2026-12-25), `docs/blocks/analysis/cherry_leaves.md` (the other
flower-leaves), `docs/blocks/analysis/oak_leaves.md` (shared leaves
mechanics), and the current ZaCraftntion code cited inline. HEAD at
analysis time: `ba14cd0`. No ids claimed: this block needs 28 states
/ 1 item / 1 tile, and its plain sibling `azalea_leaves` needs the
same again — the parent serialises allocation.

## 0. Verdict in one paragraph

Flowering azalea leaves are ordinary leaves mechanically (28 states,
distance/decay/persistent/waterlogged, 0.2/0.2, hoe, filterLight 1)
with four identity differences that a clone gets wrong: **map colour
7 PLANT, not pink** (the cherry-leaves clone trap — the flowers in
the texture do not move the map colour); **untinted pre-coloured
texture** that stays lush green in every biome and never turns
snow-white; **compost 50%**, the only leaves exception to 30%; and
**flower identity** — block and item are both in the `flowers` tag,
so bees pollinate it, the item leads/breeds bees, and it counts as
the flower enabling the 5% bee-nest roll on sapling-grown oak/birch/
cherry. Loot drops the **flowering azalea bush** (not a sapling, not
itself) at 5% plus sticks 2%. In ZaCraftntion the generic leaves
system (`LEAVES_SPECIES` descriptor, distance/decay/loot/tint) can
absorb it as one more row, but three traps are already in the tree:
the props arm **explicitly excludes azalea**
(`key.contains("_leaves") && !key.contains("azalea")`,
`builtin.rs:2158`), so naive defs would land with default props
(no random tick, wrong map/sound/drop); the loot arm does *not*
exclude azalea, so the two substring arms already disagree; and the
descriptor has no `is_flower` or compost field, so the two identity
facts have nowhere to live. The survival source chain is entirely
absent: no azalea/flowering-azalea bush, no rooted dirt, no lush
caves, no azalea tree placer — and the canopy is a **mix** (mostly
plain azalea leaves, lesser flowering), so this block should land
together with `azalea_leaves` and the bush items, never alone.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:flowering_azalea_leaves`, block + item, stack 64 | dump + Wiki |
| Hardness / blast resistance | 0.2 / 0.2 | dump + Wiki |
| Light filtering | `filterLight = 1`, diffuses sky light per layer | dump + Wiki |
| Collision / shape | full cube despite visual holes | dump `boundingBox: block` |
| Waterloggable | yes | dump states + Wiki |
| Flammable | ignite 30, burn 60; catches fire from lava | Wiki infobox (30) + fire table via oak_leaves.md |
| Map colour | **7 PLANT** (rgb 0,124,0) — same as plain azalea leaves, *not* COLOR_PINK | Wiki infobox (shared page, one value for both variants) |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | DESTROY; not sticky/slime/honey dragged | Wiki (leaves) |
| Compost | **50%** to raise level by 1 (≈4.92 bone meal per stack) — sole leaves exception; plain azalea and all other leaves 30% | Wiki |
| Sound type | dedicated `azalea_leaves`, **shared with plain azalea leaves** (break/place vol 0.85 pitch 0.8, hit 0.2/0.5, fall 0.5/0.75, step 0.1275/1.0) | Wiki + dump `sounds.json` (`block.azalea_leaves.*`; no `flowering_azalea_leaves` sounds exist) |
| Tags | block: `flowers`, `leaves`, `mineable/hoe`, `lava_pool_stone_cannot_replace`; item: `flowers`, `leaves` | Wiki data values |
| Fuel | not fuel (the bush is: 100 ticks / 0.5 items — do not copy that onto the leaves) | Wiki |
| Renewable | yes (azalea trees) | Wiki |

Dump row (26.1, identical in 1.21.11): block id 98, states 532–559,
default 559 (`distance=7, persistent=false, waterlogged=false`),
material `leaves;mineable/hoe`, item id 192. Plain sibling for
contrast: block 97, states 504–531, item 191 — same static row,
differing only in texture, flower tag, compost, and loot item.

### 1.2 Block states — 28, shared leaves mechanics

`distance` 1–7 × `persistent` × `waterlogged`, identical semantics
to oak (oak_leaves.md §1.2–1.4): taxicab distance to the nearest
`prevents_nearby_leaf_decay` block (any log/wood form; bamboo
excluded), recomputed 1 tick after a neighbour change, propagating
one leaf-step per tick (observer-detectable), player-placed =
`persistent=true` and never decays, random-tick decay only at
`distance=7 && !persistent`, waterlogged holds a contained source
that does not flow out (JE) and is left behind on break/decay/
piston-destroy. Distance maintenance is species-blind: flowering
azalea leaves count toward oak distance and vice versa, and the
azalea tree's **oak log** trunk anchors both azalea variants — there
is no azalea log and none must be invented.

### 1.3 Rendering: untinted, lush green, never snow-white

Azalea leaves (both variants) are **not biome-tinted** — "do not
change color depending on the biome… always stay lush green" and
"do not turn white during snowfall" (Wiki). The texture is
pre-coloured green with pink flower clusters; tint mode is
`LeavesTint::None`, joining cherry/pale, **not** `Biome` (oak clone)
and not `Fixed` (spruce/birch clone). One texture all faces, cutout
alpha; Fancy draws holes/inner faces, Fast renders opaque (shared).
Faithful tile verified present in both sparse packs
(`flowering_azalea_leaves.png`, 32x mean opaque RGB 100,113,60,
801/1024 opaque; 64x mean 101,116,60) — green-dominant, confirming
pre-coloured; `.mcmeta` is only `mipmap_strategy: dark_cutout`, not
animated, so no first-frame convention. Falling-leaf particles
spawn underneath; Wiki describes azalea particles as green like the
block — whether the flowering variant's particle picks up the pink
`[verify against decompiled client]`; it is not cherry's denser
pink-petal particle and must not reuse that rate/texture blindly.

### 1.4 Breaking and drops

Hardness 0.2; hoe efficient (wooden 0.15 s, stone/copper 0.1,
iron/diamond/netherite/golden 0.05), shears 0.05, sword 0.2, hand
0.3. The leaf item itself drops **only** with shears or Silk Touch.
Otherwise two independent rolls, identical for decay (Fortune 0
column); burned leaves drop nothing; explosion loot subject to
1/power drop decay:

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 flowering azalea (bush) | 5% (1/20) | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |

Identity pins: the 5% item is `flowering_azalea` the bush — plain
azalea leaves drop plain `azalea`, and neither drops a "sapling"
(there is no azalea sapling item) nor the other variant. No apple
(oak/dark-oak only). Smelting yields **leaf litter** (0.1 XP) in
current versions, same as other leaves.

### 1.5 Bee/flower identity — the reason this block exists

Flowering azalea leaves **function as flowers for bee mechanics**
(Wiki, both pages; `flowers` tag on block *and* item — plain azalea
leaves have neither). Concretely, mirroring cherry_leaves.md §1.6:

1. **Pollination**: bees target the block like any flower.
2. **Lead/breed**: holding the leaves item leads and breeds bees,
   like holding a flower (item-tag membership, so the item row must
   carry the flag, not just the block).
3. **Bee-nest roll**: oak/birch/cherry trees grown from a sapling
   within 2 blocks (including diagonally, same Y-level) of a flower
   have a 5% chance to grow with a nest (2–3 bees); flowering
   azalea leaves count as that flower — this is in fact the
   historically first leaf-flower (1.17), cherry joined later.

Boundaries: flower identity does **not** make it a dye ingredient
(the flowering azalea bush "counts as a flower for all purposes…
except for crafting dyes", Wiki; verify the leaves item likewise
before wiring any dye recipe — do not derive dye from the
`flowers` tag). It is also not a small-flower block: no support
requirement, no placement soil gate, full-cube collision — the tag
is bee-facing only. Descriptor consequence: an `is_flower: bool`
field (cherry true, flowering azalea true, everything else false,
**plain azalea false**) — not derivable from tint (pale is untinted
non-flower), map colour (7 here, 20 cherry), or name substring
(`contains("flowering")` would also catch the bush and future
blocks; and the props arm's azalea exclusion shows substring logic
already biting once).

### 1.6 Source chain: azalea tree, lush caves, bone meal

Natural: azalea trees generate **above lush caves** (surface marker
for the cave below), oak-log trunk, rooted dirt at the base (with
hanging roots below in the cave), canopy **mostly plain azalea
leaves with a lesser share of flowering** — exact weighted ratio is
configured-feature data `[verify Mojang pull; do not guess a
percentage]`. Grown: bone meal on an azalea *or* flowering azalea
bush (45% per use) grows the same tree; **which bush was used does
not influence the leaves distribution** (Wiki, explicit) — a
flowering bush does not yield an all-flowering canopy, the obvious
wrong implementation. The bush itself: generates on moss in lush
caves and on the surface above them, drops itself by hand, places
on dirt-family/moss/mud/clay soils, compost 85%, fuel 100 ticks,
pottable — all bush-block scope, but the leaves' loot item *is* the
bush, so the item row cannot land meaningfully without it. Moss
bone-meal spread can also grow flowering azalea bushes (5% per
block in the spread area, Wiki) — lush-cave system scope.

## 2. ZaCraftntion today (HEAD `ba14cd0`)

| Aspect | State in code |
|---|---|
| Block/item/tile | Absent entirely: no defs, no `LEAVES_SPECIES` row, no item row, Faithful tile unbundled (present in `~/workspace/faithful-ref/f32|f64`). Registry 538 states, tiles 129/256. |
| Generic system ready | `LEAVES_SPECIES` descriptor (name, base, `sapling_item`, `sapling_denom`, `tint: LeavesTint`, `apple`, `map_color`) + `leaves_props/leaves_state/is_leaves`; behavior distance/decay species-blind and species-preserving (`zc-behavior/src/leaves.rs`); placed-persistent generic (`zc-sim` interaction); decay loot via viewer edit; loot arm species-table-driven (`zc-items` `_leaves` arm: denom roll, sticks 2%, apple flag). A row named `flowering_azalea` makes the loot key `zc:flowering_azalea_leaves` resolve by the existing `format!("zc:{}_leaves", sp.name)` lookup, with `sapling_item: "zc:flowering_azalea"`, denom 20, `tint: None`, `apple: false`, `map_color: 7`. |
| ⚠ Props-arm exclusion | `builtin.rs:2158`: `_ if key.contains("_leaves") && !key.contains("azalea")`. Landing defs without touching this arm gives default props: no `random_tick` (never decays — but distance still updates via neighbour wake, masking it), map colour unset, generic sound, flammability 0, push Normal, `spawn_surface` default, and drop falling back to the base key instead of the loot table. The exclusion presumably anticipated azalea differing; it doesn't — static props are identical to other leaves except sound group. Fix is removing the exclusion + selecting the azalea sound, **not** a clone arm. |
| ⚠ Loot/props asymmetry | Items loot arm matches `key.contains("_leaves")` with no azalea exclusion (jungle_leaves.md flagged the disagreement). Today harmless (no azalea keys); after landing, loot would work while props silently didn't — the exact half-landed state tests must pin against. |
| Descriptor gaps | No `is_flower` field (cherry analysis already proposed it; still absent), no compost field anywhere (`ItemDef` has no `compost_chance`), `map_color` in the row is consumed nowhere (props arm hardcodes 7 / cherry 20 — flowering azalea needs 7, so it would be right by default and drift-prone), `sapling_item` name now stretches over propagule and bush — rename to `propagule_item`/`drop_item` when touching, or document. |
| Meshing/UI fixed sizes | `LEAVES_TILES: [u16; 9]` indexed by species index — must grow with the row or index panics; creative-inventory variant hiding hardcodes the nine base-state ids (`zc-ui/src/state.rs:202`) — new base must be added or all 28 variants list (or worse, the base hides). Entries-count tests move by +1 per species. |
| Sound | `SoundGroup::Leaves` generic; no `AzaleaLeaves` variant. No audio consumer yet, data-only. |
| Source chain | No azalea/flowering bush block or item, no rooted dirt, no hanging roots, no moss, no lush caves biome (5 biomes, oak trees only), no bone meal, no bee entity/nest/flower system, no particle system, no composter/furnace. First bush — hence first tree, hence these leaves — is creative/`/give`-only, and `/give` can't resolve until item rows land. |
| Shared absences | Waterlogging mechanics (state only, decay → air), shears/Silk/Fortune loot context, fire engine (30/60 inert), Fast graphics, explosion drop decay. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block row | 28 states, 0.2/0.2, filterLight 1, hoe, cutout full cube | absent; generic system ready for a descriptor row | **H** |
| 2 | Map colour | 7 PLANT (not pink) | absent; cherry-clone would give 20, props exclusion gives unset | M (clone trap) |
| 3 | Tint | untinted pre-coloured, never snow-white | `LeavesTint::None` exists; tile unbundled | M |
| 4 | Props arm | same static props as leaves + azalea sound | arm explicitly excludes azalea → default props half-landing | **H** if landed naively |
| 5 | Loot | flowering azalea bush 5%, sticks 2%, no apple; shears/Silk for leaf item | loot arm generic-ready; bush item absent so 5% roll resolves to nothing | **H** (silent) |
| 6 | Flower identity | `flowers` tag block+item: pollinate, lead/breed, nest-roll flower | no `is_flower` field, no bees/nests | M (flag cheap now) |
| 7 | Compost | **50%** (sole leaves exception) | no composter, no field; generic 30% would be wrong | L now, M at composter wave |
| 8 | Sound type | dedicated `azalea_leaves` shared with plain | generic `Leaves`, no variant | L (no consumer) |
| 9 | Canopy mix | mostly plain, lesser flowering; bush type doesn't influence distribution | no azalea tree placer, no plain sibling either | **H** (source loop) |
| 10 | Source | lush caves + surface-above marker, bone-meal bush 45%, rooted dirt base | none of the chain exists | **H** |
| 11 | Particles | falling leaves underneath, green `[verify pink flecks]` | no particle system | L (cosmetic) |
| 12 | Dye boundary | flower for bees, not a dye ingredient `[verify leaves item]` | no dye recipes; risk is deriving from future flower flag | L (negative pin) |
| 13 | Shared | waterlogging, shears/Silk/Fortune, fire, Fast, explosion decay | shared leaves deferrals | M (shared) |

## 4. Parity plan

Dependency order. Land as an **azalea family wave** (both leaves
variants + bush items), not this block alone — a flowering-only
canopy is a Minecraft impossibility and the loot item is the bush.

1. **Descriptor rows + props fix** (S): add `azalea` and
   `flowering_azalea` rows (28 contiguous states each, parent
   allocates; item/default state = base+24), `tint: None`,
   `map_color: 7`, denom 20, `apple: false`,
   `sapling_item: zc:azalea` / `zc:flowering_azalea`. Remove the
   `!key.contains("azalea")` exclusion; props arm selects
   `SoundGroup::AzaleaLeaves` (new variant, both variants) by exact
   key prefix, map stays 7 (only cherry special-cases 20). Grow
   `LEAVES_TILES`, bundle both Faithful tiles both packs
   (pack.toml + TILE_NAMES + drift count), add UI base-state ids,
   fix entries-count tests. Item rows for both leaves **and both
   bushes** (bush as material item now, block when bush wave lands —
   or pull the bush blocks forward; either way the 5% loot must
   resolve, guarded by the key-resolution test class from wave 16:
   extend it to descriptor `sapling_item` keys, which today nothing
   asserts).
2. **Descriptor identity fields** (XS, same wave): `is_flower:
   bool` (cherry + flowering azalea true; plain azalea false) and
   `compost_chance: u8` (50 flowering, 30 all other leaves) on
   `LeavesSpecies`, consumed later by bee/composter systems.
   Consume-or-delete descriptor `map_color` in the same pass
   (cherry Q3, still open) so 7 has one authority.
3. **Azalea tree placer** (M, `zc-trees` scope): oak-log trunk,
   blob canopy with weighted plain/flowering mix `[ratio verify
   Mojang configured feature]`, rooted-dirt base replacement.
   Until exact data: documented approximation with flowering as
   minority — never 100% flowering, never bush-type-dependent.
   Bone-meal growth hook waits on bush blocks + bone meal item
   (45% per use, soil gate on the bush, not the leaves).
4. **Bee/flower system** (shared, L): flower registry reading
   `is_flower` for pollination targets, lead/breed item set, and
   the sapling nest-roll scan (within 2 incl. diagonals, same Y,
   oak/birch/cherry, 5%). Flowering azalea leaves beside an oak
   sapling is the canonical test case. Dye recipes must **not**
   consume the flag `[verify]` — explicit negative.
5. **Lush caves chain** (worldgen, H for survival loop): lush
   caves biome (moss, glow berries, hanging roots), surface azalea
   tree marker above it, moss bone-meal spread growing bushes.
   Until then creative-fed, documented.
6. **Shared leaves systems** as scoped in oak/cherry analyses:
   waterlogging mechanics, shears/Silk/Fortune (Fortune denominators
   §1.4), fire engine, composter reading `compost_chance`, furnace
   leaf-litter recipe, particle system (green falling leaves;
   rate/texture `[verify]`, not cherry petal rate), Fast graphics
   owner call, explosion drop decay.

## 5. Tests to pin

- Props anti-half-landing: all 28 flowering states have blast 0.2,
  map 7, ignite/burn 30/60, `random_tick`, push Destroy,
  `spawn_surface == false`, drop None (loot table), sound
  `AzaleaLeaves` — this is the test that fails if the azalea
  exclusion survives. Plain-azalea control identical except
  `is_flower`/compost/loot item.
- Map/tint negatives: map 7 on all states (not 20 — cherry clone
  pin); `leaves_tint == None`; tile mean green-dominant (G>R) both
  packs so a greyscale or pink tile swap fails loudly.
- Loot: forced-RNG bush at denom boundary (item key
  `zc:flowering_azalea`, never `zc:azalea`, never a sapling key),
  sticks 1–2, 10k rolls never apple, decay loot = mined loot;
  descriptor `sapling_item` resolution guard for every species.
- Behaviour: canopy anchored only by oak log does not decay;
  mixed plain/flowering canopy distance-settles across variants;
  trunk removed → cascade → decay drops bush/sticks only; placed
  flowering leaves persistent beside no log never decay.
- Identity flags: `is_flower` true exactly for cherry +
  flowering azalea among leaves rows; `compost_chance == 50` here,
  30 plain azalea and oak control.
- Growth (when placer lands): canopy contains both variants with
  flowering minority, identical distribution from either bush type
  (seeded), zero rooted-dirt/log species other than oak/rooted
  dirt, obstructed clearance leaves bush ungrown.

## 6. Owner questions

1. Family-wave scope: land both leaves + bush items together
   (recommended), or pull bush blocks + rooted dirt forward into
   the same wave so bone-meal growth is testable end-to-end?
2. `--` scope: recommend holding until at least the tree placer
   (mixed canopy) lands — row+loot+colour parity alone is a correct
   cube whose identity (flower, lush caves) is deferred. Decide
   once for all leaves vs azalea specifically (cherry Q1).
3. Canopy mix ratio: accept a documented approximate minority
   share until Mojang configured-feature data is pulled, or block
   the placer on that pull?

## 7. Uncertainty

- Canopy plain/flowering weighted ratio, trunk height range, and
  rooted-dirt replacement extent: configured-feature data, not in
  dump or Wiki prose — `[verify]` Mojang data-generator pull; do
  not invent a percentage.
- Falling-particle colour/rate for the flowering variant: Wiki
  describes azalea particles as green; pink-fleck behaviour and
  constants `[verify]` decompiled client.
- Dye exclusion for the leaves item specifically (bush exclusion is
  Wiki-explicit): `[verify]` before any dye wiring.
- Map 7 / untinted / compost 50 / flower tag are Wiki-verified and
  consistent with the pre-coloured Faithful tile; dump has no map
  colours, tint, compost, or tags, so a Mojang pull remains final
  authority, as with all map colours.
- Bee-nest scan geometry (within 2 incl. diagonals, same Y) from
  Wiki; `[verify]` decompiled decorator before implementing step 4.
