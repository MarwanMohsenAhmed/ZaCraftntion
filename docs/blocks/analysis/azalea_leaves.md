# azalea_leaves — deep analysis and exact-parity plan

Status: studied; block absent. This file covers **both**
`azalea_leaves` and its sibling `flowering_azalea_leaves` (next
entry in BLOCK-LIST) because they are one canopy system: same
states, same mechanics, differing only in texture, loot item,
compost chance, and flower identity. Java Edition is the target
unless stated. Sources: PrismarineJS minecraft-data 26.1
`blocks.json`/`items.json`/`sounds.json`/`particles.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Azalea Leaves"
and "Flowering Azalea" (accessed 2026-12-25),
`docs/blocks/analysis/oak_leaves.md` (shared leaves mechanics),
`docs/blocks/analysis/cherry_leaves.md` (untinted/flower sibling),
and the current ZaCraftntion code cited inline. HEAD at analysis
time: `ba14cd0` (registry 538 states, tiles 129/256). No state,
tile, or item ids are claimed here; the parent serialises
allocation. The pair needs 56 states (2 x 28), 2 tiles, 2 leaf
items, and 2 bush items (see §3.2) when it lands.

## 0. Verdict in one paragraph

Mechanically these are ordinary leaves and the wave-14/16
descriptor system absorbs them almost for free — **except for one
live trap**: the props arm in `apply_minecraft_props` explicitly
excludes azalea (`key.contains("_leaves") &&
!key.contains("azalea")`, `builtin.rs:2158`), a leftover from
before the descriptor existed. Adding the two descriptor rows
without removing that exclusion ships leaves with default props:
no random tick (never decays), push Normal instead of Destroy,
spawnable surface, no flammability, and a default self-drop
instead of the loot table — while meshing, distance maintenance,
and decay scheduling all look correct. That is the single most
important line in this analysis. Beyond it: both variants are
**untinted pre-coloured** (`LeavesTint::None`, like cherry/pale —
the Faithful tiles measure green, not greyscale), both map colour
**7 PLANT** (flowering is *not* pink on the map), loot is azalea
bush 5% / flowering bush 5% respectively plus sticks 2%, compost
differs (30% plain, **50% flowering** — the descriptor has no
compost field yet), and only the flowering variant is a flower
for bees. The survival source chain is entirely absent: no
azalea/flowering bush blocks (BLOCK-LIST ~1129), no bone meal, no
rooted dirt, no moss, no lush caves — so the pair lands
creative-first and the bush *items* must be pulled forward or the
5% loot silently no-ops through `item_by_key`.

## 1. Minecraft spec

### 1.1 Identity and static properties (both variants unless noted)

| Property | Value | Source |
|---|---|---|
| Identifiers | `minecraft:azalea_leaves`, `minecraft:flowering_azalea_leaves`; block + item each, stack 64 | dump + Wiki |
| Hardness / blast resistance | 0.2 / 0.2 | dump (`resistance`) + Wiki |
| Light filtering | `filterLight = 1`, diffuses sky light per layer | dump + Wiki |
| Collision / shape | full cube despite visual holes | dump `boundingBox: block` |
| Waterloggable | yes | dump states + Wiki |
| Flammable | ignite 30, burn 60; catches fire from lava | Wiki infobox (30) + fire table via oak_leaves.md |
| Map colour | **7 PLANT** (rgb 0,124,0) — both variants | Wiki infobox |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | DESTROY; not sticky/slime/honey dragged | Wiki |
| Compost | plain **30%**, flowering **50%** to raise level by 1 | Wiki |
| Sound type | dedicated `azalea_leaves`, shared by both variants (break/place vol 0.85 pitch 0.8, hit 0.2/0.5, fall 0.5/0.75, step 0.1275/1.0) | Wiki + dump `sounds.json` (`block.azalea_leaves.*`; no `flowering_azalea_leaves` sound entries exist) |
| Tags | plain block: `leaves`, `mineable/hoe`, `lava_pool_stone_cannot_replace`; flowering block adds `flowers`; item tags mirror (`leaves`, flowering also `flowers`) | Wiki data values |
| Renewable | yes (azalea trees) | Wiki |

Dump rows (26.1): `azalea_leaves` block id 97, states 504–531,
default 531 (`distance=7, persistent=false, waterlogged=false`);
`flowering_azalea_leaves` block id 98, states 532–559, default
559. Material `leaves;mineable/hoe` both. Item ids 191/192. The
dump `drops` field is `[]` for both because the loot is
conditional — §1.4 is authoritative, as with oak/cherry.

### 1.2 Block states — 28 each, shared leaves mechanics

`distance` 1–7 x `persistent` x `waterlogged`, identical semantics
to oak (oak_leaves.md §1.2–1.4): taxicab distance to the nearest
log/wood anchor (any species/form; bamboo excluded), recomputed
1 tick after a neighbour change, propagating one leaf-step per
tick, player-placed = `persistent=true` and never decays,
random-tick decay only at `distance=7 && !persistent`,
waterlogged leaves hold a contained source that does not flow
out (JE) and is left behind on break/decay/piston-destroy.
Distance maintenance is species-blind across the whole leaves
family: azalea leaves count toward oak distance and vice versa,
and the azalea tree's oak-log trunk anchors both variants. There
is no state linking the two variants — a flowering leaf never
becomes plain or vice versa; the mix is fixed at tree generation.

### 1.3 Rendering: pre-coloured lush green, never tinted

Unlike oak/jungle/acacia/dark oak/mangrove (greyscale x foliage
colormap), azalea leaves **do not change colour by biome** — Wiki:
"always stay lush green", and they do not turn white during
snowfall. Flowering leaves are likewise untinted; the pink is in
the texture. This is the cherry/pale mode, `LeavesTint::None`,
not spruce/birch `Fixed(rgb)` and emphatically not `Biome`:
cloning the oak row would multiply an already-green texture by
plains foliage `#77AB2F` and double-darken it. Measured on the
bundled-source Faithful tiles: `azalea_leaves` mean opaque RGB
(91,116,44) at 32x / (93,118,45) at 64x; `flowering_azalea_leaves`
(100,113,60) / (101,116,60) — green with pink flower pixels
raising the red channel, versus oak's neutral (144,144,144)
greyscale. One texture all faces, cutout alpha, Fancy/Fast as
shared leaves. Both `.mcmeta` files are only
`mipmap_strategy: dark_cutout`, **not** animated textures — no
first-frame convention needed.

### 1.4 Breaking and drops

Hardness 0.2; hoe is the efficient tool (wooden 0.15 s,
stone/copper 0.1, iron/diamond/netherite/golden 0.05), shears
0.05, sword 0.2, hand 0.3. The leaf item itself drops **only**
with shears or Silk Touch. Otherwise two independent rolls,
identical for decay (Fortune 0 column); burned leaves drop
nothing; explosion loot subject to 1/power drop decay:

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 azalea (from plain) / 1 flowering azalea (from flowering) | 5% (1/20) | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |

The bush drop is variant-exact: plain leaves never drop a
flowering bush and flowering leaves never drop a plain bush
(Wiki intro + table footnote). No apple roll. Smelting either
variant yields **leaf litter** (0.1 XP); leaves are not fuel.
Note the loot item is the *bush* (`azalea` / `flowering_azalea`,
dump items 205/206) — a plant block, not a sapling; there is no
azalea sapling item in Minecraft.

### 1.5 Flower identity — flowering variant only

Flowering azalea leaves function as a flower for all bee
mechanics: pollination target, leading/breeding bees with the
item, and — the load-bearing one — they count as the "flower
within 2 blocks" that enables the 5% bee-nest roll when
oak/birch/cherry saplings grow (same role as cherry leaves,
cherry_leaves.md §1.5). Plain azalea leaves are **not** a flower
in any of these. The identity must be data (`is_flower` on the
descriptor row), never derived from tint or name substring:
cherry leaves are untinted *and* flowers, pale oak leaves are
untinted and not, plain azalea is untinted and not — every
shortcut misclassifies one sibling. Flowering leaves are also
the only leaves besides cherry in the `flowers` tag.

### 1.6 Falling-leaf particles

Azalea leaves emit falling-leaf particles underneath the block
that drift slowly down, green like the block (Wiki). The particle
type is the shared `tinted_leaves` entry (dump `particles.json`
id 36; cherry and pale oak have their own types, azalea does
not). [verify] whether flowering leaves emit pink-tinted
particles or the same green — Wiki states the plain case only.
Purely client-side ambience; no particle system exists yet
(shared with cherry §1.5).

### 1.7 Natural generation and the azalea tree

Both variants generate only as azalea-tree canopy. Wild azalea
trees generate on the surface above lush caves (the flowering
bush on the surface is the marker), with an oak-log trunk, a
rooted-dirt block at the base, hanging roots below into the cave,
and a canopy that is mostly plain azalea leaves with a lesser
share of flowering. Bone-mealing an azalea or flowering azalea
bush (45% per use [verify exact chance against decompiled
`AzaleaBlock`]) grows the same tree; **which bush variant is used
does not influence the leaves distribution** (Wiki) — the canopy
mix is a property of the tree feature, not the input. Exact
canopy shape/mix ratio needs Mojang configured-feature data, not
Wiki prose; do not hand-tune a ratio and call it parity. The bush
itself also generates on moss inside lush caves and from
bone-mealing moss (5% flowering per affected block in the
3x3–7x7 spread), and places on the dirt-family soil set plus
moss/clay/farmland/mud/muddy roots.

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No azalea keys in `crates/` except the
  props-arm exclusion `!key.contains("azalea")`
  (`builtin.rs:2158`). `LEAVES_SPECIES` has 9 rows (oak legacy +
  spruce..mangrove, bases 314–510); `leaves_props`/`is_leaves`/
  `leaves_state` are descriptor-generic and need no change.
- **The exclusion trap.** The generic leaves props arm
  (blast 0.2, map 7/cherry-20, `SoundGroup::Leaves`, ignite/burn
  30/60, `random_tick`, push Destroy, `spawn_surface = false`,
  `drop = None`) is gated `key.contains("_leaves") &&
  !key.contains("azalea")`. It presumably dates from when azalea
  keys were anticipated but unimplemented. If the descriptor rows
  land first, every azalea state gets `BlockProps::DEFAULT`:
  never random-ticks (no decay), piston-pushable, mobs spawn on
  it, non-flammable, and the base-key default drop makes mining
  yield the leaf item without shears. Distance maintenance would
  still work (descriptor-driven), so the bug presents as "leaves
  that never decay and drop themselves" — visible, but only in
  survival. Fix is deleting the exclusion (both variants then
  take map 7 correctly; the cherry-20 special-case is
  prefix-gated and unaffected) plus a dedicated sound group.
- **Sound.** No `SoundGroup::AzaleaLeaves`; generic `Leaves`
  would be data-wrong (same class as cherry leaves' dedicated
  type). No audio consumer yet, so this is data parity only.
- **Loot arm is ready but starved.** `resolve_loot`
  (`zc-items/src/lib.rs:529`) matches `key.contains("_leaves")`
  with **no** azalea exclusion — inconsistent with the props arm,
  and the inconsistency is exactly what would make the trap above
  half-work. Species lookup is
  `key.starts_with("zc:{name}_leaves")`, so descriptor names must
  be `"azalea"` and `"flowering_azalea"` to resolve
  `zc:azalea_leaves` / `zc:flowering_azalea_leaves`. But
  `sapling_item` would point at `zc:azalea` / `zc:flowering_azalea`
  bush items that do not exist; `item_by_key` returns `None` and
  the 5% roll silently yields nothing — the wave-12 missing-item
  failure mode, which the key-resolution guard test does not
  cover because it checks descriptor *form* keys and recipe keys,
  not `sapling_item`. Extend the guard to `sapling_item` in the
  same change.
- **Meshing/UI.** `LEAVES_TILES` is `[u16; 9]` indexed by species
  (`tiles.rs:398`); tint resolves via `leaves_tint` (None ->
  `TintChannel::None`, correct for both). Creative-inventory
  variant hiding hardcodes the nine base-state ids
  (`zc-ui/src/state.rs:202`); the two new base ids must join that
  list or 54 variant states flood the inventory. Faithful tiles
  exist unbundled in f32/f64 (`azalea_leaves.png`,
  `flowering_azalea_leaves.png`).
- **Descriptor field gaps.** `LeavesSpecies` has no `compost`
  (30 vs 50 unrepresentable; no compost consumer exists yet —
  shared with all leaves at 30) and no `is_flower` (flowering
  azalea + cherry true, everything else false). `map_color` in
  the row is decorative; the props arm is the authority (drift
  risk already flagged in birch/cherry analyses).
- **Source chain absent.** No bush blocks/items, bone meal,
  rooted dirt, moss block, lush-caves biome, hanging roots, bees,
  composter, furnace (leaf-litter smelt), shears/Silk/Fortune,
  particle system, or waterlogging mechanics — the shared
  deferral set, plus the azalea-specific generation chain.

## 3. Gap table and plan

### 3.1 Gaps, dependency order

| # | Gap | Size | Owner |
|---|---|---|---|
| 1 | Props-arm azalea exclusion (§2) — must be removed in the same commit as the rows, with a regression test asserting azalea props equal oak props except sound | XS | zc-registry |
| 2 | Two descriptor rows (`azalea`, `flowering_azalea`; tint None, denom 20, apple false, map 7) + 56 `leaves_def` states + 2 tiles both packs + `LEAVES_TILES` 9->11 + UI base-id list + 2 leaf items | S | registry/meshing/render/ui/items |
| 3 | Bush items `zc:azalea` / `zc:flowering_azalea` pulled forward as material items (blocks land later at BLOCK-LIST ~1129) + guard test extended to `sapling_item` | XS | zc-items |
| 4 | `SoundGroup::AzaleaLeaves` (both variants) | XS | zc-registry |
| 5 | Descriptor `is_flower` + `compost_chance` fields (cherry true/30, flowering azalea true/50, plain azalea false/30, rest false/30) — data now, consumers with bees/composter | XS | zc-registry |
| 6 | Azalea bush blocks + bone-meal growth + azalea tree placer (oak trunk, rooted dirt base, canopy mix from configured-feature data) | M | behavior/terrain, own wave |
| 7 | Lush caves: biome, moss, rooted dirt, hanging roots, surface marker generation | L | zc-terrain, own programme |
| 8 | Shared: shears/Silk/Fortune loot context, waterlogged decay leaves water, fire engine, composter, furnace leaf-litter, bees/nest roll, falling-leaf particles, Fast graphics | — | recorded deferrals |

### 3.2 Landing shape (one commit, family criteria)

Append both rows at the end of `LEAVES_SPECIES` (indices 9, 10;
existing indices are load-bearing for `LEAVES_TILES` and
`leaves_species_index`). States append-only after current
registry end, 28 contiguous per variant in the established
d/p/w order, item state = base+24 (d7 p0 w0). Keys
`zc:azalea_leaves/d{d}.p{p}.w{w}` and
`zc:flowering_azalea_leaves/d{d}.p{p}.w{w}`. Delete the props-arm
exclusion; add the sound group and set it for azalea keys (arm
split or key check inside the leaves arm — do not widen the
cherry map special-case). Append bush material items at the end
of `ITEMS` (append-only ids; the wave-12 lesson). Bundle both
Faithful tiles in both packs with pack.toml + TILE_NAMES entries;
no `[tint]` entries needed since vertex tint is None. Extend the
key-resolution guard to every `LEAVES_SPECIES.sapling_item`.

### 3.3 Exact tests to pin

- Props parity: both variants blast 0.2, map 7, ignite/burn
  30/60, random_tick, push Destroy, spawn_surface false,
  drop None, sound AzaleaLeaves — the anti-exclusion pin.
- `leaves_props`/`leaves_state` round-trip all 56 states;
  distance recompute and d7 decay preserve variant (flowering
  decays as flowering, loot is flowering bush).
- Loot: plain -> `zc:azalea` at denom 20, flowering ->
  `zc:flowering_azalea` at denom 20, sticks 1/50 both, no apple
  either, no cross-variant bush (the variant-exact negative).
- Tint channel None for all 56 states (anti-oak-clone pin);
  tile per variant.
- Creative inventory: exactly one entry per variant.
- Anchor: oak log anchors both; bamboo anchors neither;
  azalea leaves propagate distance to oak leaves and vice versa.

## 4. Owner questions

1. Land the pair now creative-first with bush items pulled
   forward (recommended — descriptor cost is S and it closes the
   leaves family), or hold for the bush/bone-meal wave so the
   survival loop arrives whole?
2. `is_flower` + `compost_chance` descriptor fields now (data
   only, recommended — prevents a later sweep misclassifying
   plain azalea/cherry/pale) or with their consumers?
3. `--` at family criteria once §3.2 + §3.3 land, with
   generation/bees/particles as recorded deferrals (consistent
   with sibling leaves), or hold for the lush-caves loop?
4. Accept Wiki values (map 7 both, compost 30/50, untinted)
   pending a Mojang data-generator pass, as with sibling leaves?

## 5. Uncertainty flagged, not invented

- Bone-meal growth chance on the bush (45% from secondary
  sources) — verify against decompiled `AzaleaBlock` before the
  bush wave.
- Flowering-variant falling-particle colour (green vs pink) and
  rate — Wiki documents plain only.
- Canopy plain/flowering mix ratio and tree shape — needs Mojang
  configured-feature data; no ratio is asserted here.
- Compost 50% for flowering leaves is Wiki-direct (and the
  4.92-bone-meal average is consistent); dump has no compost data.
- Map colours are Wiki-sourced throughout the leaves family; the
  dump carries none.
