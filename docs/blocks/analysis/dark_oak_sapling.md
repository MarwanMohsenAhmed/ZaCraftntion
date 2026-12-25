# dark_oak_sapling — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 / 1.21.11 `blocks.json` +
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Sapling" / "Dark Oak" / "Dark Forest" / "Tree" (from memory of the
articles — figures not in the dump are flagged `[verify]`),
`docs/blocks/analysis/oak_sapling.md` (shared sapling systems: cross
geometry, support predicate, pop drops, tree-gen extraction — specified
there, referenced here, not re-derived), the spruce/jungle sapling
analyses (2x2 mega detection precedent), and the current ZaCraftntion
code cited inline. No ids are claimed; allocation needs are stated for
the parent ledger to serialise.

## 0. Verdict in one paragraph

Dark oak sapling is the first **mega-only** sapling: a single sapling
**never grows, ever** — no tree, no error, it just sits at stage 1
forever, silently eating bone meal. Growth requires a 2x2 square of
dark oak saplings, and any one of the four advancing triggers the
dark oak tree (2x2 trunk, broad flat canopy, horizontal branch logs),
consuming all four. Everything else about the row is the shared sapling
template (2 `stage` states, hardness/blast 0, no collision, cross
model, dirt-family support, self-drop, compost 30%, fuel 100). In
ZaCraftntion nothing of the loop exists: no sapling row **and no item**
(unlike oak, whose item at least drops from leaves), no dark oak log or
leaves for it to grow into or drop from (only `dark_oak_planks` exists,
wave 5), no cross geometry, no support system, no tree placer, no dark
forest biome to source it from. The species-specific work is small but
sharp: a `MegaOnly` grower kind in the sapling descriptor (a copied
oak/spruce grower would wrongly grow singles — spruce and jungle fall
back to a small tree, dark oak and pale oak must not), the 2x2
detection shared with spruce/jungle/pale, and the dark oak tree shape.
Allocation for the row: **2 state ids, 1 tile id, 1 item id** (new item,
append-only). Prerequisites outside the row: dark oak log family
(12 states, 4 tiles) + dark oak leaves (28 states, 1 tile) — 6 tiles
total against an atlas at 62/64, so atlas growth is a hard prerequisite
for the complete loop, not a follow-up.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:dark_oak_sapling`, block + item, stack 64 | data (block id 31, item id 55, both versions identical) |
| Hardness | 0.0 (instant break, any tool/hand) | data |
| Blast resistance | 0.0 | data (`resistance`) |
| Luminous / light filtering | emission 0, `filterLight = 0` | data |
| Collision | **none** — empty collision shape, walk-through | data `boundingBox: empty` |
| Outline/targeting shape | centred box ~12/16 wide × 12/16 tall `[verify: exact box not in dump, same open item as oak]` | Wiki/model |
| Render model | **cross**: two diagonal quads, cutout alpha, same texture both stages, no tint (pre-coloured) | Wiki/model; Faithful tile verified §2 |
| Waterloggable | **no** — only `stage` state; flowing water breaks it, drops item | data states |
| Replaceable | no — must be broken, not overwritten `[verify, oak §1.1]` | Wiki |
| Push reaction | DESTROY (piston pops it, drops item) | Wiki |
| Flammable | plant class; ignite/burn odds conflict across sibling analyses (30/60 spruce vs 60/100 acacia) `[verify from Mojang fire data once for all saplings]` | Wiki Fire table |
| Map color | 7 PLANT (all saplings except cherry 20, pale oak 6, per acacia analysis) `[verify]` | Wiki infobox |
| Sound group | grass | Wiki |
| Compost | 30% chance to raise compost level by 1 | Wiki |
| Fuel | **100 ticks** (smelts 0.5 items). Note: `oak_sapling.md` §1.1 says "not a fuel" — that is the outlier; spruce/acacia analyses and the Wiki furnace list agree on 100 for all saplings. Reconcile in the oak file when saplings land | Wiki furnace list |
| Renewable | yes, but only via the 2x2 loop: dark oak leaves drop it at 5% (§1.6), and four are consumed per tree | Wiki |

### 1.2 Block states — 2

`stage` ∈ {0, 1} (data: state ids 41–42, default 41 = stage 0).
Identical semantics to oak: invisible growth progress, placed at
stage 0, each successful advance flips 0→1, the next advance attempts
growth. The dark-oak twist is entirely in what that attempt does (§1.4):
for a lone sapling it does nothing, and the sapling **stays stage 1**
(not reset to 0), retrying on every later advance — so completing a 2x2
around an old stage-1 sapling lets the next advance from any of the
four grow the tree immediately.

### 1.3 Support: placement and survival

Shared sapling rule (oak §1.3): survives only on dirt-family support
directly below (dirt, grass block, podzol, coarse dirt, rooted dirt,
mycelium, farmland, moss block, mud, muddy mangrove roots
`[verify exact tag membership]`); whitelist, not solidity. Placement
refused without support below the target cell; support loss / water
inflow / piston push pops it **and drops the item**. Not a support
itself. Dark-oak-specific consequence: a valid 2x2 needs **four**
supported cells — one sapling of the square on stone is unplaceable
there, and breaking one support under a planted 2x2 pops that sapling
(dropping it), silently breaking the square; the remaining three then
never grow. No partial-growth or warning exists in MC; match that.

### 1.4 Growth — 2x2 only, single never grows

Random tick and bone meal drive the same `advance()` as oak (light
≥ 9 in the cell **above** the sapling + 1/7 roll per random tick;
bone meal 45% per use, ignores light, consumed on failure). The
difference is the tree-grower: dark oak's grower has **only a mega
feature and no single feature** (JE `TreeGrower.DARK_OAK`; pale oak is
the same shape). Growth attempt algorithm:

```
advance():                      # stage 1 sapling at pos
    for (dx, dz) in {(0,0), (-1,0), (0,-1), (-1,-1)}:
        if the 2x2 square with corner pos+(dx,dz) is all
           dark_oak_sapling (any stage):
            grow dark oak tree at that corner; consume all 4; return
    # no complete square: NOTHING happens. Sapling stays stage 1.
```

- **Single / incomplete square / mixed species**: never grows. A 2x2
  of 3 dark oak + 1 oak (or spruce, etc.) does not grow; a 2x3 or
  larger patch grows from whichever complete 2x2 sub-square the
  advancing sapling belongs to `[verify: corner scan order when two
  overlapping squares both complete — first match in offset order
  wins, JE behaviour]`. Contrast spruce/jungle: incomplete square
  falls back to the small tree. **This fallback must not be copied.**
- **Stage of the other three is irrelevant** — only the triggering
  sapling must be stage 1 and pass its advance roll; freshly planted
  stage-0 neighbours are consumed all the same `[verify]`.
- **Bone meal on a lone sapling**: valid target, consumed, 45% roll
  advances stage 0→1; at stage 1 every further application is consumed
  and does nothing (particles still show). This is the classic player
  trap and it is MC-true — parity means keeping it, not "fixing" it
  (owner question §6 only if he wants a deviation).
- **Timing**: each of the four saplings random-ticks independently
  (light gate per sapling — shade one corner and it never advances,
  but it doesn't need to: any one trigger suffices). Expected time to
  tree is therefore **faster** than oak's ~16 min mean: roughly the
  minimum over four two-advance processes, ≈ 6–8 min in full daylight
  `[estimate, not a spec number]`. Bone meal: apply to one sapling
  repeatedly; expected ≈ 4.4 per tree, same as oak, **if** the square
  is complete before starting.
- **Clearance/failure**: the tree feature checks its volume for
  replaceable cells (air, leaves, saplings, plants `[verify exact
  set]`); obstruction → growth fails, **all four saplings remain**
  (trigger stays stage 1), retry on later advances. The canopy is wide
  (§1.5), so low ceilings and nearby walls block it more often than
  oak; the minimum-size profile is a configured-feature parameter
  `[verify from Mojang data]`. Support blocks under the 2x2 trunk
  convert to dirt on growth (grass/farmland/etc. → dirt, all four
  cells) `[verify]`. No podzol conversion (that is mega spruce/pine
  only — do not copy).
- **Bee nests**: oak/birch sapling growth near flowers can generate a
  bee nest; dark oak is **not** in that set `[verify]` — no nest
  decorator on the dark oak feature. No bee system exists yet anyway.

### 1.5 The tree — dark oak (roofed forest form)

One form only; there is no small dark oak tree anywhere in JE
(worldgen dark forest trees are the same 2x2 form).

- **Trunk**: 2x2 column of `dark_oak_log` axis=y, height roughly
  6–9 `[verify: trunk placer base 6 + randA 2 + randB 1 from memory
  of the configured feature — exact distribution needs Mojang
  worldgen data]`. The four sapling cells become the trunk base.
- **Branches**: near the top, horizontal branch logs extend outward
  from the trunk (axis=x/z following direction), typically a few
  branches of length 1–2 `[verify count/length distribution]`, each
  carrying canopy. This is why dark oak canopies look flat-topped and
  wide rather than conical/blob.
- **Canopy**: broad, layered dark oak leaves (non-persistent, distance
  derived), extending ~2 blocks beyond the trunk footprint, denser
  and darker than oak; exact layer radii/trim are foliage-placer
  parameters `[verify]`. Leaves fill replaceable cells only, never
  overwrite solid blocks.
- **Mushrooms: none.** Huge brown/red mushrooms generate in dark
  forest **biome** worldgen as a separate feature; the dark oak tree
  feature has no mushroom decorator, and sapling-grown trees never
  produce mushrooms, vines, cocoa, or any hanging decoration. (The
  pale garden / creaking heart association is pale oak, next in list —
  not dark oak.) If mushrooms are wanted they are their own
  blocks/feature, not a sapling output.
- **Worldgen form**: dark forest (roofed forest) biome generates these
  trees densely, canopy overlapping into near-darkness at ground level
  (mob spawning in daytime under canopy is an emergent light effect,
  not a tree property). Woodland mansions also sit in dark forest.
  None of that is sapling behaviour, but it is the only natural source
  (§1.6), so `--` scoping must decide if biome obtainability counts.

### 1.6 Obtaining, breaking, drops

- **Source**: dark oak leaves (decay or mining) drop dark oak sapling
  at **5%** base, Fortune 1/16, 1/12, 1/10 (same table as oak)
  `[verify]`, plus sticks 2% (1–2), **no apple** (oak-only). Shears /
  Silk Touch on leaves drop the leaf block, no sapling roll. Wandering
  trader sells saplings `[verify dark oak in trade list]`; creative
  inventory / give. Natural first acquisition requires a dark forest
  tree (or mansion/trader) — there is no other biome source, which
  makes the 4-for-1 consumption the real economy: one tree's canopy
  must yield ≥ 4 saplings on average to be self-sustaining (it does,
  comfortably, at 5% over a large canopy).
- **Breaking the sapling**: hardness 0, instant, drops **itself ×1**
  always (data `drops: [55]` = its own item), any tool, Fortune/Silk
  irrelevant. Support-pop, water-break, piston-destroy, explosion
  (blast 0, drop-decay 1/power) all drop the item. Burned: no drop.
- **Interactions**: pottable (`potted_dark_oak_sapling`, BLOCK-LIST
  line 438 — pot system scope); composter 30%; fuel 100; endermen
  cannot hold it `[verify]`; observer sees stage change and growth;
  no collision, no movement slowing, not a redstone conductor.

## 2. ZaCraftntion today

Shared sapling absences are documented in oak §2 and not repeated in
full; this is the dark-oak delta.

| Aspect | State in code |
|---|---|
| Registry | **No row.** `BUILTIN_COUNT = 179` (`zc-registry/src/builtin.rs:11`); grep for `dark_oak` in `crates/` hits only `dark_oak_planks` (state, tile, item, map colour 26) and the `PLANKS` group. |
| Item | **Does not exist at all** — worse than oak (material row, unplaceable) and acacia (also absent). `zc-items/src/lib.rs:153` has only `material("zc:oak_sapling")`. No loot table can roll a dark oak sapling because there is nothing to roll. |
| Growth output blocks | **Absent.** No `dark_oak_log` family (log/stripped/wood/stripped-wood × axis = 12 states; oak family machinery at builtin helpers is oak-hardcoded), no `dark_oak_leaves` (28 distance/persistent/waterlogged states; leaves maintenance + loot in `zc-behavior/src/leaves.rs` / `zc-items` anchor on oak). A grown tree today would have literally nothing to place. BLOCK-LIST order puts dark_oak_log at line 76 and dark_oak_leaves at 114 — both after this sapling, so the loop cannot close in list order without pulling them forward (owner/parent sequencing call, §6). |
| Tile/atlas | No tile bundled. Faithful `dark_oak_sapling.png` verified present in both local refs (f32 32×32, ~42% opaque, sample RGB 31,101,25; f64 64×64, ~40% opaque) — pre-coloured, **no tint**, cutout. Atlas `BUILTIN_TILE_COUNT = 62` of 64 (`zc-meshing/src/tiles.rs:9`): sapling tile alone fits (63), but sapling + log end/side + stripped end/side + leaves = 6 tiles → 68 > 64. **Atlas growth gates the complete loop.** |
| Cross geometry / support / pop drops | All absent, shared with oak (oak §2/§5 B1–B2): mesher emits boxes only, no support predicate or placement hook, `BehaviorOutcome` has no loot-drop channel. |
| Growth engine / 2x2 detection | Absent. Random-tick dispatch is wired (3/section, seeded RNG, sky-darkening; grass brightness-above precedent), but there is no sapling advance, no 2x2 square scan, and no grower-kind concept. Spruce/jungle analyses specify 2x2 detection **with single-tree fallback** — dark oak needs the same scan with the fallback explicitly disabled, which is a descriptor flag, not a code fork. |
| Tree generation | Terrain-only oak placer (`zc-terrain/src/features.rs` `place_trees_in_column`), generation-time chunk-column painting, no 2x2 trunk, no branch logs, no clearance-failure semantics, not callable from behavior. Dark oak shape (2x2 trunk + branches + wide canopy) is new work in the shared tree-gen extraction (oak §4 step 4), and its edit volume (trunk 24–36 logs + branches + large canopy, plausibly 150–300 edits `[estimate]`) is the biggest of any sapling tree so far — the growth edit cap (oak B4) must be sized for this, and neighbour-wakeup dedup verified, or a dark oak growth stalls a tick on the owner's Vega. |
| Biome / source | No dark forest biome (terrain has Ocean/Plains/Forest/Desert/RockyHills), no huge mushrooms, no mansion, no wandering trader. Even with the full loop implemented, survival acquisition is impossible until a biome/structure/trade source lands — creative/give only. Same `--` scoping question as spruce (taiga) and jungle. |
| Bone meal / composter / pot / furnace | None exist. Fuel value has an item field ready (`fuel_block(key, state, 100)` precedent from acacia analysis) but no furnace consumer; compost has no field/system. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block + item existence | 2 states, placeable, stack 64 | neither exists; only planks | **H** |
| 2 | Mega-only growth rule | single/incomplete/mixed **never** grows; stays stage 1 | no growth at all; risk is copying spruce/jungle fallback later | **H** (species-defining) |
| 3 | 2x2 detection + consume four | any corner triggers, stages of others irrelevant, all 4 consumed | no scan, no sapling engine | **H** |
| 4 | Tree form | 2x2 trunk 6–9, branch logs axis-correct, wide canopy, supports→dirt | no dark oak log/leaves rows; terrain oak placer only | **H** |
| 5 | Cross rendering | two diagonal cutout quads, no tint | mesher boxes only (shared, oak B1) | **H** |
| 6 | Support whitelist + pop-with-drop | dirt-family only; pop drops item | no predicate/hook/drop channel (shared, oak B2) | **H** |
| 7 | Leaves loot source | 5% sapling (Fortune table), sticks 2%, no apple | no dark oak leaves, loot oak-hardcoded | **H** for loop closure |
| 8 | Bone meal trap | consumed on lone sapling, does nothing at stage 1 | no bone meal item/use system | M |
| 9 | Clearance failure | obstructed → no edits, all 4 saplings remain | no clearance semantics in any tree code | M |
| 10 | Collision/targeting/light | no collision, ~12/16 outline, filter 0 | no row; trivial once added via Cross shape | M |
| 11 | Water/piston/explosion drops | break + drop item | piston Destroy classification ready; drop channel missing (shared) | M |
| 12 | Survival source | dark forest biome / mansion / trader | no biome/structure/trader; creative-only | M (`--` scope) |
| 13 | Compost 30%, fuel 100, map 7, grass sound, flammability | metadata | fuel field exists, no furnace; no compost field; props fields exist | L |
| 14 | Potted variant | flower pot | no pots | L |
| 15 | Mushrooms | **not** a tree output; biome feature only | absent entirely — correctly not sapling scope | — |
| 16 | Random-tick/light infra | 3/section, raw brightness ≥9 above | **already wired** ✓ | — |

## 4. Parity plan

Dependency order. Steps 1–2 are the shared systems specified in oak
§4; dark-oak-specific work is steps 3–5. Allocation (parent ledger
serialises): **2 state ids, 1 tile id, 1 item id** for the row;
prerequisites outside the row: log family 12 states / 4 tiles, leaves
28 states / 1 tile.

### Step 1 — Shared prerequisites (oak §4 steps 1–2, 4)

Cross geometry (`BlockShape::Cross`, cell-light convention, outline-box
targeting, no collision), support predicate/group + sim placement
can-survive hook + pop-with-drop channel in `BehaviorOutcome`, and the
shared tree-shape extraction (`zc-trees` recommendation, oak B3) with
clearance-check + edit-cap semantics. **Atlas growth before or with
this species** (62/64, loop needs 6 tiles). None of this is
dark-oak-specific; it is listed because landing the row without it
ships a decorative cross that can never grow — the spruce analysis's
warning applies verbatim, doubled: even a perfect row + engine grows
nothing without log/leaves rows.

### Step 2 — Species descriptor with grower kind (the architectural point)

Sapling behaviour must be data, not per-species code forks. Descriptor
per species: sapling states/item/tile, log family + leaves states,
leaves loot table (sapling %, sticks, apple flag — dark oak: 5%, 2%,
no apple), map colour, fuel, compost, and **grower kind**:
`Single` (oak/birch/acacia/cherry), `SingleOrMega` (spruce/jungle),
**`MegaOnly` (dark oak, pale oak)**. The advance function is shared:
stage flip, then per kind — Single grows, SingleOrMega scans 2x2 then
falls back, MegaOnly scans 2x2 then does nothing. This one enum is the
difference between parity and the most visible possible bug (a lone
dark oak sapling growing a tree). Leaves distance maintenance and
decay loot likewise key off the descriptor (any-log anchor, per-species
loot), ending the oak hardcoding the acacia/jungle analyses flagged.
Whether the descriptor lands with oak (first sapling) or is retrofitted
when dark oak arrives is sequencing; retrofitting after spruce/jungle
fallback code exists is exactly how the fallback leaks into dark oak —
recommend descriptor from the first sapling wave.

### Step 3 — Registry rows + tile + item

Two appended states, keys `zc:dark_oak_sapling` (stage 0) and
`zc:dark_oak_sapling/stage1` (encoded-key convention, leaves
precedent), helpers via the species descriptor. Row: opacity 0,
emission 0, Cutout, `BlockShape::Cross`, has_collision false, hardness
0.0, ToolTag::None; props blast 0, push Destroy, random_tick true,
replaceable false, map_color 7 `[verify]`, sound Grass, drop
`Some("zc:dark_oak_sapling")`, spawn_surface false, sight_opaque
false, flammability plant-class `[verify odds — settle once for all
saplings]`. Tile: append `dark_oak_sapling`, copy Faithful f32/f64
PNGs into both packs + pack.toml (credit already in pack headers),
`TILE_NAMES` + drift guard, no tint entry. Item: new
`fuel_block("zc:dark_oak_sapling", <stage0 state>, 100)` — stack 64,
placeable stage 0, fuel value stored for the furnace wave. Creative
inventory hides the stage-1 state (variant filter precedent).

### Step 4 — Dark oak log family + leaves (loop closure)

Pull forward from BLOCK-LIST lines 76/114 or accept a non-closing
loop until those waves (owner call §6): log/stripped/wood/stripped-wood
× axis x/y/z via the generalised log-family machinery (pale_oak_wood
analysis already forces species generalisation — dark oak is another
consumer, not another clone), axe-strip, fuel 300, flammability 5/5
`[verify dark oak log odds]`, map colours end/bark `[verify]`;
leaves 28 states with descriptor-driven distance maintenance, decay,
and loot (5% sapling / 2% sticks / no apple), tint = fixed dark green
or biome foliage `[verify: dark oak leaves tint behaviour — leaves
texture is greyscale in Faithful like oak, tint colour to confirm]`.
Tiles: log side/top, stripped side/top, leaves (verify all five in
f32/f64 refs at implementation; sapling tile already verified).

### Step 5 — Growth: 2x2 scan + dark oak tree shape

In the shared sapling module: on advance at stage 1 with kind
MegaOnly, scan the four corner offsets for a complete same-species
2x2 (stage-agnostic); no square → return no edits (sapling stays
stage 1, bone meal already consumed by the use path — test this).
Square found → call tree-gen with dark oak parameters: clearance check
over trunk+canopy volume (fail → no edits, all four remain), then
placements: 2x2 trunk axis=y height per distribution, branch logs
axis-correct, canopy leaves non-persistent with correct distance
states written directly, four support cells → dirt, four sapling cells
consumed as trunk base. Edit cap sized for this tree (measure actual
edit count in tests; assert ≤ cap; dedup neighbour wakeups). RNG from
the caller's seeded stream only (replay determinism). Chunk-border
rule: if any part of the 2x2 or tree volume is in an unloaded chunk,
abort growth with no partial edits (jungle analysis recommendation;
dark oak's wide canopy makes border cases common, not rare).

### Step 6 — Bone meal + consumers (shared, oak §4 step 5)

Bone meal item + use-on-block advance (45%, consumed regardless —
including the lone-sapling trap), composter 30% and furnace fuel 100
when those systems land, potted variant with flower pots. Dark oak
adds no new consumer; it only adds the test that bone meal on a single
sapling is consumed and grows nothing.

### Tests (exact assertions)

Registry: 2 states, stage accessors round-trip, keys unique, props
exact (blast 0, push Destroy, random_tick, drop self, opacity 0, map
7). Item: stack 64, places stage 0, fuel 100. Meshing: exactly 2
cross quads, cutout, sapling tile, no tint, cell light; no collision;
raycast hits outline box only. Placement/support: on
dirt/grass/coarse/podzol ok; stone/sand/planks/leaves refused; break
one support under a planted 2x2 → that sapling pops + 1 item drop,
other three remain and do not grow. **Mega-only rule (the headline
tests)**: lone stage-1 sapling + 1000 forced successful advances
(random tick and bone meal) → zero edits, still stage 1, bone meal
consumed each time; 3 dark oak + 1 oak square → no growth; 2x2 with
trigger at each of the four corners → grows; other three at stage 0 →
grows; all four consumed, trunk base 2x2 axis=y at the square, four
supports converted to dirt; obstructed canopy (stone in volume) → no
edits, all four saplings intact; branch logs axis matches direction;
canopy leaves non-persistent, distance ≤ 6, no solid overwritten;
growth edit count ≤ cap; same seed → identical tree hash; 2x2
straddling unloaded chunk → abort, no partial tree. Loot: break
sapling → 1 item; dark oak leaves decay rolls 5% sapling / 2% sticks /
never apple (forced RNG boundaries); pop/water/piston → item drop.
Light gate: brightness 8 above → no advance in 1000 ticks; 9 → advance
on forced roll. Save/replay: stage-1 sapling and grown tree
round-trip identical.

## 5. Architecture blockers

### B1. Grower-kind descriptor vs per-species forks — species-defining

Three grower behaviours exist in MC (single, single-or-mega,
mega-only) and the difference is one branch. If sapling growth is
written per species by copying the previous species (the pattern the
planks/log analyses keep warning against), dark oak inherits spruce's
fallback and lone saplings grow trees — wrong in the most visible way
possible, and pale oak (next in list) repeats it. The descriptor +
`GrowerKind` enum (step 2) makes mega-only a data value with a test,
not a code path someone must remember to delete. Same descriptor
carries leaves loot (apple flag, sapling %) and log/leaves anchors,
ending oak hardcoding for decay/loot.

### B2. Loop closure vs BLOCK-LIST order

The sapling (line 55) precedes its own output blocks (dark_oak_log
76, dark_oak_leaves 114) and its biome source (no line — terrain
work). Landing in strict list order ships a plantable cross that can
never grow and never drops from anything: studied `-` honestly, but
`--` is impossible until log/leaves land, and survival obtainability
until dark forest (or trader/mansion) lands. Options: pull log+leaves
forward into the sapling wave (bigger wave, closed loop, testable
growth), or land row+engine and track loop closure as deferred.
Recommend pull-forward for whichever sapling species goes first as the
descriptor proof, and dark oak specifically should not be that proof
species — oak (item exists, log/leaves exist, single growth) proves
the engine; dark oak then proves MegaOnly + 2x2 trunk as data.

### B3. Shared plant systems (oak B1–B3) — cross, support, tree-gen

Unchanged from oak: box-only mesher, no support predicate/placement
hook/pop-drop channel, terrain-only tree placer. Dark oak adds weight
to each: widest canopy (clearance + edit cap + chunk-border abort),
2x2 trunk (tree-gen must place multi-cell trunks and branch axes —
spruce/jungle mega share this), four-support conversion. Edit volume
is the performance risk on the owner's machine: cap, dedup wakeups,
and measure; do not assert Vega performance from sandbox numbers.

### B4. Atlas headroom — 62/64, loop needs 6 tiles

Sapling tile fits alone (63/64); sapling + log family (4) + leaves (1)
= 68/64 does not. Atlas growth (grid + tint-mask widening) is a hard
prerequisite for loop closure, already flagged due in waves 5–7.
Sequence it before the first sapling family wave, not after.

### Non-blockers checked

Random-tick dispatch + seeded RNG + sky-darkening (wired); light
queries + grass brightness-above helper; items/loot/item-drops engines
(descriptor loot table is data); piston Destroy classification
(props-driven); mining hardness-0 path; log axis states exist as a
pattern (oak family) pending generalisation; leaves distance states +
maintenance exist as a pattern pending descriptor; Faithful sapling
tile present both resolutions, pre-coloured, cutout; u16 state space
(179 + 2 + 12 + 28); save palette encoded-key precedent for stage 1.
Mushrooms correctly out of scope (biome feature, not tree output).

## 6. Open questions for owner

1. **Proof species / sequencing**: oak first to prove cross+support+
   growth (log/leaves/item already exist), dark oak after as MegaOnly
   data — or strict BLOCK-LIST order with dark oak row landing before
   its log/leaves? Recommendation: oak proves the engine; pull dark
   oak log/leaves forward into its wave so the loop closes and growth
   is testable end-to-end.
2. **Bone-meal trap parity**: keep MC behaviour (bone meal consumed on
   a lone dark oak sapling, grows nothing) or deviate with feedback
   (refuse use / hint)? Recommendation: parity; it is the defining
   dark oak lesson and pale oak shares it.
3. **Tree-shape fidelity**: exact dark oak feature parameters (trunk
   height distribution, branch count/length, canopy layers, clearance
   profile) need a Mojang worldgen data pull; Wiki-level statistical
   parity is the alternative (same open call as oak §6.1 — decide once
   for all species). Dark oak is the species where statistical
   approximation is most visible (flat wide canopy silhouette).
4. **`--` scope**: does done require survival obtainability (dark
   forest biome with dense dark oak + huge mushrooms, or trader), or
   is creative/give + closed 2x2 loop enough, biome tracked separately?
   Same call as spruce/jungle; answer once, apply to all saplings.
5. **Fuel reconciliation**: oak_sapling.md says saplings are not fuel;
   Wiki + sibling analyses say 100 ticks. Confirm 100 for all saplings
   and fix the oak file in the sapling wave (no code impact until
   furnace lands).
6. **Flammability odds**: sibling analyses conflict (30/60 vs 60/100)
   for all saplings — settle from Mojang fire data in the same pull
   as question 3, or accept plant-class approximation until fire
   engine exists (data-only until then).

## 7. Size estimate

Row/tile/item: XS. MegaOnly scan + trap semantics: XS given the shared
sapling engine (one enum arm + headline tests). Dark oak tree shape in
shared tree-gen: S–M (2x2 trunk + branches + wide canopy; spruce/jungle
mega forms share the multi-cell trunk machinery, canopy parameters are
data). Loop closure: log family generalisation consumer S (once
pale_oak_wood forces it), leaves descriptor consumer S. Shared
prerequisites dominate as in oak §7: cross geometry M, support system
M, tree-gen extraction M–L, atlas growth M, bone meal S–M. Dark oak
reaches plantable/growable parity when steps 1–5 land; `--`
additionally needs bone meal, exact-or-accepted tree parameters per
owner call, and the biome/source decision. Pale oak sapling (next in
list) then becomes a descriptor row + tree shape, including its own
2x2-only rule — dark oak is where that rule gets proven.
