# cherry_sapling — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data (local `~/workspace/minecraft-data-ref/`,
1.21.11 `blocks.json` read directly for this file), Minecraft Wiki
"Sapling" / "Cherry" / "Tree" / "Bee Nest" / "Pink Petals" (from memory of
the articles — figures not in the dump are flagged `[verify]`),
`docs/blocks/analysis/oak_sapling.md` and `birch_sapling.md` (shared sapling
systems: cross geometry, support predicate, pop drops, growth dispatch,
tree-gen extraction — specified there, only cherry deltas repeated here),
and the current ZaCraftntion code cited inline. No ids are claimed;
allocation needs are stated for the parent ledger to serialise.

## 0. Verdict in one paragraph

Cherry sapling does not exist in ZaCraftntion at all — no block, no item,
no tile — and neither do the blocks it grows into: only `cherry_planks`
landed (wave 5). The sapling row is the same trivial 2-state cross plant
as oak/birch, but cherry is the **hardest common tree shape** of the
sapling set: its trunk placer forks into 1–3 horizontal-then-up branches
and its foliage placer makes a wide, flat canopy (radius ~4) with leaves
hanging below the branch ends. Neither the terrain oak blob placer nor a
birch-style straight trunk can approximate it without looking wrong, so
cherry is the species that forces the shared tree engine (`zc-trees`,
oak_sapling.md §4 step 4) to support **branching trunk placers and
hanging foliage**, not just height/radius parameters. Two commonly
misremembered points, stated plainly: **pink petals do not spawn when a
cherry sapling grows** (petal patches are cherry-grove worldgen
decoration, a separate block), and **cherry is in the bee-nest set**
(oak/birch/cherry grown near flowers, 5%) `[verify]`. Allocation:
**2 state ids, 1 tile id, 1 new item id** for the sapling itself;
prerequisites outside the row: cherry log family (12 states, 4 tiles)
and cherry leaves (28 states, 1 tile) — atlas is 62/64, so the sapling
tile fits (63) but the family does not; atlas growth gates completion.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:cherry_sapling`, block + item, stack 64 | dump |
| Hardness | 0.0 (instant break, any tool/hand) | dump |
| Blast resistance | 0.0 | dump (`resistance`) |
| Luminous / light filtering | emission 0, `filterLight = 0` | dump |
| Collision | **none** (`boundingBox: empty`) | dump |
| Outline/targeting shape | small centred box, cross-plant class (commonly 12/16 × 12/16) `[verify: exact box not in dump]` | Wiki/model |
| Render model | **cross**: two diagonal quads, cutout alpha, same texture both stages, **no tint** (pink/green pre-coloured) | Wiki/model + Faithful file |
| Waterloggable | no (only `stage` state); flowing water breaks it, drops item | dump states + Wiki |
| Replaceable | no — must be broken, not placed over `[verify]` | Wiki |
| Push reaction | DESTROY (piston pops it, drops item) | Wiki plant rules `[verify per-block]` |
| Flammable | plant class; exact ignite/burn odds `[verify]` (do not copy grass 60/100 unverified) | Wiki Fire table |
| Map color | `[verify]` — PLANT (7) is the generic sapling guess; cherry-family blocks use pink/terracotta colours (planks = 36 in code), so do not assume 7 | — |
| Sound group | grass | Wiki `[verify]` |
| Compost | 30% chance to raise compost level by 1 | Wiki |
| Fuel | **100 ticks (5 s)** — all saplings burn; note `oak_sapling.md` §1.1 says "not a fuel", which conflicts with birch/acacia analyses and the Wiki furnace table; reconcile as 100 for every species | Wiki fuel table |
| Renewable | yes — 5% drop from cherry leaves (§1.5) | Wiki |
| Obtaining (survival) | cherry leaves decay/mining; cherry grove biome trees; wandering trader sells saplings `[verify: cherry in trade list + price]` | Wiki |

### 1.2 Block states — 2

`stage` ∈ {0, 1} (dump: 2 values, default stage 0). Identical render and
properties; pure growth counter, same as oak/birch. No `waterlogged`, no
facing, no 2×2 mega form — cherry has **no mega variant**; four saplings
in a square grow (or fail) independently, unlike spruce/jungle/dark oak.

### 1.3 Support and survival

Identical to oak/birch (oak_sapling.md §1.3): survives only on the
dirt-family support set + farmland (dirt, grass block, coarse dirt,
podzol, rooted dirt, mycelium, moss block, mud, muddy mangrove roots,
farmland `[verify: exact tag membership]`). Placement refused without
valid support below; support removed/converted, water flowing in, or
piston push → pops off and **drops itself as an item**. Not a support
itself; nothing rests on it. Cherry has no special soil (unlike mangrove
propagule / pale oak's pale moss associations) — a cherry sapling on
podzol or farmland is legal MC behaviour.

### 1.4 Growth

Same engine as oak (oak_sapling.md §1.4): random tick, raw brightness of
cell **above** ≥ 9 and `nextInt(7) == 0` → advance; stage 0→1, next
advance attempts tree; failure (obstructed) stays stage 1 and retries.
Mean planting→tree ≈ 16 min in full daylight. Bone meal: 45% advance per
use `[verify]`, ignores light, consumed on failure too. No light/support
species deltas.

**Tree shape — the cherry delta.** One form only (no fancy/mega split),
but structurally unlike oak/birch:

- **Branching trunk**: a short main trunk (roughly 4–6 logs `[verify:
  base height + rand ranges]`) that forks into **1–3 branches**
  `[verify: branch count distribution]`; each branch runs horizontally
  outward 1–3 blocks `[verify]` then turns up 2–4 `[verify]`, logs along
  the horizontal run using axis x/z states (log family axis states are
  required, not just vertical logs). Total tree height roughly 5–8
  `[verify]`, but canopy **width** is the signature: foliage radius ~4
  `[verify]` around branch ends, far wider than oak's radius 2.
- **Hanging foliage**: leaves also generate in short columns hanging
  **below** branch-end canopy edges (1–2 deep, probability-based
  `[verify]`) — the drooping silhouette. A blob placer with bigger
  radius does not reproduce this; foliage placement needs a
  hang-below-edge pass.
- Leaves are `persistent=false`, distance derived from nearest log
  (branch logs included — distance anchor must be "any cherry log",
  which the oak-hardcoded leaves maintenance cannot do today, §2).
  Cherry leaves are **fixed pink, no biome tint** (texture pre-coloured;
  contrast oak leaves greyscale + tint). Falling pink-petal particles
  drift from cherry leaves client-side — cosmetic particle system,
  absent here, `[verify: emission rate]`; not a block behaviour.
- **Clearance volume is large**: canopy radius ~4 + hanging leaves means
  growth needs a wide replaceable volume; obstruction failure is much
  more likely than oak in tight spaces, and the failure check must cover
  branch paths, not just a trunk column + blob. Exact clearance profile
  is configured-feature data, not in the dump `[verify against Mojang
  worldgen data]`.
- Support block under the grown tree converts to dirt (grass/farmland
  etc.) `[verify: which supports convert]`, same as oak.
- **Bee nest**: cherry is in the sapling bee-nest set with oak and birch:
  grown within 2 blocks of flowers → 5% chance of a bee nest on the trunk
  `[verify: cherry inclusion, radius, nest facing/placement on a
  branching trunk]`. No bees/nests/flowers exist yet — tree-growth scope,
  recorded so the growth hook is designed once for all three species.
- **Pink petals: NOT a growth output.** Petal patches (`pink_petals`,
  facing + `flower_amount` 1–4 per dump) generate as ground decoration
  around cherry trees **in cherry grove worldgen only**; a player-grown
  cherry tree spawns no petals. If the owner expects petals under grown
  trees, that would be a deliberate non-MC deviation — flag, don't
  silently add. Petals as a block (placeable, bone-meal-spreadable,
  support rules) are their own BLOCK-LIST row, later wave.

### 1.5 Breaking and drops

Hardness 0: instant break, drops **itself ×1** always (dump `drops: [54]`,
the sapling item), no tool requirement, Fortune/Silk irrelevant.
Support-pop, water-break, piston-destroy all drop the item. Explosion:
blast 0, drop subject to explosion decay. Burned: no drop.

Source loop — cherry leaves loot: sapling **5%** base (Fortune
denominators presumably 1/16, 1/12, 1/10 like oak `[verify]`), sticks 2%
(1–2), **no apple** (apple is oak/dark-oak only — copying the oak loot
arm wholesale would invent cherry apples; same trap class as jungle's
2.5% sapling rate). Shears/silk collect leaves themselves (enchantment
scope, absent).

### 1.6 Interactions summary

- Flower pot: `potted_cherry_sapling` exists (dump; drops pot + sapling)
  — pot system scope, own BLOCK-LIST row.
- Composter 30%, fuel 100 (§1.1) — neither system exists yet; item row
  should carry fuel 100 from day one (fuel is item-side data, furnace
  consumer later).
- Endermen cannot pick it up `[verify]`; not a redstone conductor;
  observer sees stage change + growth; no collision, entities pass
  through; does not slow movement.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Cherry footprint | **Planks only.** `zc:cherry_planks` opaque cube (`zc-registry/src/builtin.rs:895`), map colour 36 (`builtin.rs:1062`), item fuel 300 (`zc-items/src/lib.rs:116`), member of `PLANKS` tag group (`lib.rs:457`). No cherry log/stripped/wood, no cherry leaves, no sapling block/item/tile. Planks are creative-only (no survival source) until log/leaves/sapling land — this block is what closes the loop. |
| Registry | `BUILTIN_COUNT = 179` (`builtin.rs:11`); no sapling rows of any species (oak item-only). |
| Item | No `zc:cherry_sapling` item (unlike oak, whose material row exists). New item id needed; must be a `block_item` from birth, not a material placeholder. |
| Shape/meshing | No cross geometry — `BlockShape` closed enum, box-only mesher (oak_sapling.md §2/B1). Cherry sapling tile would render as nothing (Empty) or a wrong box (NonFull) today. |
| Tile/atlas | `BUILTIN_TILE_COUNT = 62`/64 (`zc-meshing/src/tiles.rs:9`). Faithful `cherry_sapling.png` verified present in f32 ref (also `cherry_log`, `cherry_log_top`, `stripped_cherry_log(+_top)`, `cherry_leaves` + `.mcmeta`, `pink_petals`, `pink_petals_stem`). Sapling tile = 63/64; family needs +5 more (log side/top, stripped side/top, leaves) → **overflow; atlas growth is a hard prerequisite for the family**, sapling row alone fits. Cherry leaves `.mcmeta` = animated texture (first-frame convention per pack rules; falling-petal particles are separate). |
| Support/pop/growth infra | Random-tick dispatch + seeded RNG + brightness-above helper wired (grass/leaves precedent). Support predicate, placement can-survive hook, pop-with-drop channel: **absent** (oak_sapling.md B2). Bone meal: absent. |
| Tree generation | Terrain-only oak blob placer (`zc-terrain/src/features.rs`), generation-time, chunk-column output. No branching trunk, no hanging foliage, no runtime placement, no clearance-failure semantics. Cherry shape is unrepresentable in current parameters (height + canopy layers). |
| Leaves maintenance | Oak-hardcoded: distance anchor = oak log family, loot arm = oak table (sapling/stick/**apple**). Cherry canopy placed today would decay off its own trunk and drop apples. Species descriptor (log set, leaves states, loot table, tint mode) is the forcing refactor — cherry + jungle + acacia analyses all land on it. |
| Biomes/worldgen | 5 biomes, oak trees only; no cherry grove, no pink petals decoration, no bee nests/flowers. Survival obtainability of the first cherry sapling has no source until grove worldgen or trader — creative/`/give` first (owner question §6). |
| Tint | Shader tint exists for grass/foliage/water; cherry sapling + leaves must be **untinted** (pre-coloured pink) — tile must not enter the tint mask (mask is u64, atlas growth widens it; sequence together). |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block existence | 2 states, placeable | absent entirely (block, item, tile) | **H** |
| 2 | Growth output | branching cherry tree, wide hanging canopy | no cherry log/leaves to place; no runtime tree placer | **H** |
| 3 | Tree shape engine | branch placer (1–3 forks, horizontal runs, axis logs) + radius-~4 foliage + hanging leaves | oak blob parameters only; shape unrepresentable | **H** (shared `zc-trees` must grow branch/hang primitives) |
| 4 | Cross rendering | diagonal cutout quads, untinted | box-only mesher | **H** (shared, oak B1) |
| 5 | Support whitelist + pop-drop | dirt-family + farmland; pop drops item | no predicate/hook/drop channel | **H** (shared, oak B2) |
| 6 | Growth loop | light ≥9 above, 1/7, stage 0→1→tree, bone meal 45% | dispatch infra ready; no sapling arm, no bone meal | **H**/M |
| 7 | Leaves loot source | cherry leaves: sapling 5%, sticks 2%, **no apple** | no cherry leaves; oak loot arm would drop apples + oak saplings if copied | **H** (species descriptor) |
| 8 | Leaves decay anchor | distance from any cherry log (branches count) | oak-log-hardcoded maintenance | **H** (species descriptor) |
| 9 | Atlas headroom | — | 62/64; sapling fits, family (+5 tiles) overflows | **H** for family sequencing |
| 10 | Pink petals | grove worldgen decoration; **not** sapling output | absent; risk is adding them wrongly to growth | M (design trap) |
| 11 | Bee nest 5% near flowers | oak/birch/**cherry** set | no bees/nests/flowers | L (future; design hook once) |
| 12 | Falling petal particles | cosmetic drift under cherry leaves | no particle system | L |
| 13 | Fuel 100 / compost 30% | item metadata | no item; fuel field exists item-side, compost system absent | L |
| 14 | Map color / flammability / outline box | exact values | unverified — do not guess from planks 36 or PLANT 7 | L |
| 15 | Survival source | cherry grove biome, wandering trader | no grove/trader; creative-only until then | M (`--` criteria, §6) |
| 16 | Potted variant | `potted_cherry_sapling` | no pots | L (future) |
| 17 | Cherry planks chain | log → 4 planks, `#planks` ingredient | planks + tag group already landed ✓; log→planks recipe arm missing with log family | —/M |

## 4. Parity plan

Shared steps are specified in oak_sapling.md §4 (cross geometry, support
system, growth dispatch, bone meal) and birch_sapling.md (species
descriptor); below is cherry sequencing + deltas. Allocation (parent
serialises): sapling **2 states, 1 tile, 1 item**; prerequisites cherry
log family **12 states, 4 tiles, 4 items** (log/stripped/wood/stripped-wood
× axis x/y/z, oak-family pattern) and cherry leaves **28 states, 1 tile,
1 item** (distance × persistent × waterlogged, oak-leaves pattern);
recipes: cherry log/wood/stripped → 4 cherry planks (extend log→planks
any_of group per species — note current `LOGS` group is oak-only and
feeds oak planks; species-correct result needs per-species groups or a
species field on the recipe).

1. **Atlas growth first** (16×16 grid + tint-mask widening): family needs
   6 tiles total, headroom is 2. Landing sapling alone at 63/64 strands
   the family; do growth before or with this wave (oak B5, now forced).
2. **Species descriptor** for log/leaves/sapling families (log state set,
   leaves state set + tint mode, loot table, sapling item, tree shape
   kind): migrate oak onto it, prove on cherry. Cherry loot row: sapling
   5% / sticks 2% / apple **none**. Leaves tint mode: none (fixed pink).
   Decay anchor: any log of same species (branch logs included).
3. **Cherry log family + leaves rows/tiles/items** via descriptor;
   axe-strip works on cherry log/wood (strip mapping per species);
   log→planks recipe; creative inventory hides axis/distance variants.
4. **Cross geometry + support system** (oak steps 1–2, unchanged):
   sapling rows stage 0/1, hardness/blast 0, opacity 0, Cutout, Cross,
   no collision, push Destroy, random_tick, drop self, sound grass,
   map color/flammability only once verified (§6), item `block_item`
   with fuel 100. Tile from Faithful f32/f64, untinted, cutout.
5. **`zc-trees` branch/hang primitives + cherry shape**: trunk placer
   with branch count/horizontal-run/up-turn parameters, axis-correct
   branch logs; foliage placer radius ~4 with hanging-leaf pass below
   canopy edges; clearance check over branch paths + canopy volume
   (fail = no edits, stay stage 1); leaves written non-persistent with
   correct distance (or legacy + maintenance settle — pick once for all
   species); support→dirt conversion; edit cap sized for cherry
   (canopy radius 4 ⇒ several hundred leaf cells worst case — measure
   relight/remesh cost on owner's Vega, cap + assert, oak B4).
   Parameters from Mojang configured-feature data if pulled, else
   statistical parity from Wiki ranges with every number marked
   approximate in code (granite-pocket precedent) — owner call §6.
   Bee-nest hook: growth outcome carries optional nest placement slot
   (oak/birch/cherry), no-op until nests/flowers exist. **No pink
   petals in growth outcome** — explicitly.
6. **Growth arm + bone meal** (oak steps 4–5): species-parameterised
   advance; cherry shape selected by descriptor. Deterministic caller
   RNG so replays reproduce branch layout exactly.
7. **Worldgen (deferred, `--` decision)**: cherry grove biome + petal
   patches + falling-petal particles; wandering-trader sapling trades.
   Until then cherry is creative/`/give`-sourced but fully renewable
   once one sapling exists (leaves 5% loop).

### Tests (exact assertions, cherry-specific; shared sapling tests per oak)

Registry: 2 sapling states, stage accessors round-trip, props exact
(blast 0, push Destroy, random_tick, drop self, opacity 0, untinted
tile). Item: block_item places stage 0; fuel 100. Placement/support:
dirt/grass/coarse/podzol succeed, stone/sand/planks/leaves refused;
support break → pop + exactly 1 sapling drop; piston/water pop + drop.
Growth: light 8 above → no advance in 1000 forced ticks; light 9 +
forced roll → stage 1; second advance → tree: trunk+branch logs all
cherry family, horizontal branch logs axis x/z correct, branch count
1–3, canopy leaves cherry non-persistent distance ≤6 from a cherry log,
hanging leaves present below at least one canopy edge under forced RNG,
**zero pink_petals placed**, support converted to dirt, sapling cell =
log; obstructed branch path (stone in volume) → no edits, stays stage 1;
same seed → identical tree hash; edit count ≤ cap. Loot: cherry leaves
decay/mining forced rolls → sapling 5% boundary, sticks 2%, **apple
never** in 10k rolls; decay: cherry canopy with trunk removed decays,
with branch log present does not. Recipe: cherry log → 4 cherry planks
(not oak); mixed cherry+oak planks craft table via `PLANKS`. Bone meal:
45% boundary advance/no-advance, consumed either way, works at light 0.
Save/replay: stage-1 round-trips; grown cherry replay-identical.

## 5. Architecture blockers

### B1. Branching trunk + hanging foliage vs blob placer — the cherry blocker

Current tree code parameterises trunk height + canopy layers. Cherry
needs a different placer *kind*: fork generation (branch origin height,
horizontal run with axis logs, up-turn), foliage centred on multiple
branch ends, and a hanging-leaf pass. If `zc-trees` is designed around
oak/birch parameters only, cherry (and acacia's leaning trunk, fancy
oak's branches) will force a rewrite. Design the shape API as composable
placers (trunk placer × foliage placer, MC's own decomposition) from the
start; cherry and fancy oak then share the branch primitive. Clearance
checking must also generalise from "column + blob" to "every placed cell
replaceable" over the generated placement list — validate-then-commit
the whole list, which also gives obstruction-failure semantics for free.

### B2. Species descriptor (log/leaves/loot/tint) — shared, forced here

Oak-hardcoded leaves maintenance + loot (apple!) + tint assumptions break
on cherry in three visible ways (canopy rots, apples drop, pink leaves
tinted green). Descriptor table per species, oak migrated, cherry as
proof — same conclusion as jungle/acacia analyses; cherry adds the
tint-mode axis (none vs biome) and branch-log decay anchors.

### B3. Atlas growth — now on the critical path

62/64 tiles; cherry family = 6 tiles. Atlas grid + u64 tint-mask widening
must land before/with this family, and cherry tiles must stay out of the
tint mask in the widened scheme. Sequencing decision for parent: growth
as its own step first (recommended — every following family needs it).

### B4. Edit volume / tick cost

Radius-~4 canopy + hanging leaves = the largest common tree edit set
(hundreds of cells + per-edit neighbour wakeups + relight/remesh).
Needs explicit cap, schedule dedup, and a measured cost on the owner's
machine (Vega iGPU, weak-device-first rule) before `--`. Random-tick
growth is one-shot and rare, so risk is a frame hitch, not sustained
load — but assert the bound.

### Shared blockers (specified in oak_sapling.md §5)

Cross geometry (B1 there), support predicate + placement hook + pop-drop
channel (B2), runtime tree-gen extraction to `zc-trees` (B3), bone-meal
use system. Cherry adds nothing to those designs except: untinted cross
tile, bee-nest hook shared with oak/birch, and no-petals rule.

### Non-blockers checked

Random-tick dispatch/seeded RNG/brightness helper wired; log axis states
pattern exists (oak family) for branch logs; leaves distance states +
maintenance pattern exists; `PLANKS` group already includes cherry;
Faithful tiles present f32 (sapling/log/stripped/leaves/petals);
hardness-0 mining path; piston Destroy classification props-driven;
u16 state space (179 + 2 + 12 + 28); save palette encoded-key convention
for stage/distance variants.

## 6. Open questions for owner

1. **Tree parameter fidelity**: pull Mojang configured-feature data for
   exact cherry branch/foliage numbers (branch count, run lengths,
   radius, hang probability, clearance), or statistical parity from Wiki
   ranges marked approximate? Cherry has more parameters than oak, so
   guessing shows more. Recommendation: statistical now, exact with the
   worldgen data pull (pockets/grove).
2. **Sequencing**: atlas growth → descriptor → cherry family + sapling
   as one wave, or sapling row first (decorative, can't grow) while
   family waits? Recommendation: family together; a sapling that cannot
   grow is a painted cross.
3. **Pink petals**: confirm MC behaviour (grove worldgen only, never from
   grown saplings) vs deliberate deviation (petals under grown trees
   because it looks right)? Recommendation: MC-true; petals arrive with
   grove worldgen / as placeable block.
4. **`--` criteria**: does cherry `--` require cherry grove worldgen
   (survival obtainability + petal patches + falling-petal particles),
   or is creative-sourced + renewable loop enough? Same question as
   birch/jungle/acacia — decide once for all species.
5. **Bee nest hook**: design growth outcome with nest slot now
   (oak/birch/cherry) or retrofit when bees land? Recommendation: slot
   now, no-op.
6. **Verify list before coding rows**: map color, flammability odds,
   outline box, sound group, support-tag membership, bone-meal 45%,
   leaves Fortune denominators, trader availability/price, bee-nest
   inclusion/radius. None should be copied from oak/planks by analogy.

## 7. Size estimate

Sapling row/tile/item: XS (given cross+support). Cherry log family +
leaves via descriptor: S–M (descriptor itself M, pays for every species;
oak migration included). Atlas growth: M, due regardless, now blocking.
`zc-trees` branch/hang placers + cherry shape + clearance/cap: M–L, the
real cost — but fancy oak and acacia reuse the branch primitive, so it
is bought once. Growth/bone-meal arms: S given shared systems. Grove
worldgen + petals + particles: L, deferred per §6.4. Cherry reaches
plantable/growable/renewable parity with steps 1–6; `--` additionally
needs verified metadata (§6.6), bee-nest behaviour when bees exist, and
the owner's worldgen decision.
