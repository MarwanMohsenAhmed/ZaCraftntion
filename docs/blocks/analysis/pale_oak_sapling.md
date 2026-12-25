# pale_oak_sapling — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` / `items.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Pale Oak"
(read 2026-12-25), Wiki "Sapling" / "Eyeblossom" (search excerpts,
2026-12-25), the 24w40a snapshot writeup (tis.codes) for worldgen
decoration probabilities, `docs/blocks/analysis/oak_sapling.md` (shared
sapling systems — cross geometry, support predicate, runtime tree
generation; this file does not repeat that design, only the pale-oak
deltas), `pale_oak_wood.md` / `pale_oak_planks.md` (species context), and
current ZaCraftntion code cited inline. No ids are claimed; allocation
needs are stated for the parent ledger to serialise.

**Newer-block caution** (same as pale_oak_wood.md): pale oak arrived in
Java 1.21.4 (The Garden Awakens). Anchor numbers to the local 26.1 dump
where it carries them; Wiki-only values are flagged `[verify]`. One
low-quality guide found during research claimed pale oak needs pale moss
support, 45% advance per random tick, and bone meal grows the tree in one
application — all three contradict the Wiki and the shared sapling rules
in oak_sapling.md §1.4 and are rejected here; do not re-import them.

## 0. Verdict in one paragraph

Mechanically this is the **dark-oak sapling rule with pale-oak output**:
a lone sapling **never** grows — growth requires four pale oak saplings
in a 2×2 square, producing a thick 2×2 trunk with irregular branch logs
and a dark-oak-like canopy. The pale-garden specifics are almost entirely
**negative** for the sapling path, and getting them wrong is the trap:
a sapling-grown pale oak has **no creaking heart, no pale hanging moss,
no pale moss ground patch, and no eyeblossoms** — all of those are
worldgen-only decorations of naturally generated pale garden trees
(creaking heart 20% per natural tree; hanging moss rolled per log/leaf;
eyeblossom is a ground flower of the biome, never part of the tree).
Implementing decorations in the growth path would be visibly wrong and
would create a creaking-heart farm Minecraft does not allow. In
ZaCraftntion nothing pale exists yet except the `zc:pale_oak_planks`
key sitting in the `PLANKS` crafting group (`zc-items/src/lib.rs:459`,
block not yet landed): no sapling row/item/tile, no pale oak log family
or leaves for it to grow into or drop from, no pale garden biome, and
none of the three shared sapling systems (cross geometry, support
predicate + pop drops, runtime tree generation — oak_sapling.md §4).
Allocation for this row: **2 state ids, 1 tile id, 1 item id** (unlike
oak, no pre-existing material item to convert). Prerequisites outside
the row: pale oak log family (12 states) + pale oak leaves (28 states)
from their own BLOCK-LIST rows, plus atlas growth (62/64 tiles today).

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:pale_oak_sapling`, block + item, stack 64 | data (block id 32, item id 56) |
| Hardness / blast resistance | 0.0 / 0.0 (instant break, any tool/hand) | data |
| Luminous / light filtering | emission 0, `filterLight = 0` | data |
| Collision | **none** (`boundingBox: empty`) | data |
| Outline/targeting shape | centred box narrower/shorter than a cube, commonly 12/16 × 12/16 `[verify: exact box not in dump]` | Wiki/model, cf. oak_sapling.md §1.1 |
| Render model | **cross**: two diagonal quads, cutout alpha, same texture both stages, **no tint** (texture pre-coloured grey-brown; Faithful sample RGB 118,95,90, ~41% opaque at 32×) | Wiki/model + local Faithful refs |
| Waterloggable | **no** — only `stage` state; flowing water breaks it (drops item) | data states |
| Replaceable | no `[verify, shared sapling rule]` | Wiki |
| Push reaction | DESTROY (piston pops it, drops item) `[verify pale-specific; generic sapling]` | Wiki |
| Flammable | plant class, commonly ignite 60 / burn 100 `[verify]` | Wiki Fire table |
| Map color | `[verify — do not copy oak's 7 PLANT or planks' 14 without a source]` | — |
| Sound group | grass `[verify generic]` | Wiki |
| Compost | 30% chance to raise compost level by 1 | Wiki "Sapling" |
| Fuel | **100 ticks** (smelts 0.5 items) — note oak_sapling.md §1.1 says "not a fuel"; Wiki "Sapling" fuel section and the acacia_sapling analysis say all saplings burn 100 ticks. Reconcile across sapling files; 100 is the sourced value | Wiki "Sapling" |
| Renewable | yes, but only via the 2×2 loop (§1.4) — a single sapling is a dead end until three more are obtained | Wiki |

### 1.2 Block states — 2

`stage` ∈ {0, 1} (data: state ids 43–44, default 43 = stage 0). Identical
semantics to oak (oak_sapling.md §1.2): invisible growth progress, placed
= stage 0, each successful advance flips 0→1 and the next advance attempts
the tree. The 2×2 rule (§1.4) changes what "attempts the tree" means, not
the stage machine: a lone sapling still advances 0→1 on schedule, then
every further advance fails the 2×2 check and it **stays stage 1
indefinitely** — it is not stuck/dead, completing the square later lets
the next advance grow the tree `[verify: stage retention on failed 2×2
check, inferred from shared SaplingBlock.advanceTree behaviour]`.

### 1.3 Support: placement and survival

Wiki "Pale Oak" planting list (read 2026-12-25): dirt, grass block,
coarse dirt, podzol, mycelium, rooted dirt, moss block, **pale moss
block**, farmland, mud, muddy mangrove roots. This is the shared sapling
whitelist (oak_sapling.md §1.3) **plus pale_moss_block** — the support
predicate must be species-aware or, better, the whitelist is one shared
set that gains pale moss when that row lands; either way a pale oak
sapling on pale moss is valid and an oak sapling on pale moss is also
valid in JE (same support tag) `[verify: tag membership vs per-species
list — Wiki lists per species but JE implements one dirt-family tag plus
farmland; pale_moss_block membership in that tag is the thing to check
against Mojang tag data]`. **Pale moss is not required** — dirt/grass
work anywhere, in any biome; there is no biome gate on planting or
growth. Placement refusal, support-loss pop-and-drop, water-break, and
piston-destroy are the shared rules (oak_sapling.md §1.3). Of the support
set, ZaCraftntion today has dirt, grass (+snowy), coarse dirt, podzol
(+snowy); mycelium, rooted dirt, moss block, pale moss block, farmland,
mud, muddy mangrove roots are all absent rows.

### 1.4 Growth — the 2×2 rule (the species-defining delta)

Random tick and bone meal drive the same advance function as oak
(light ≥ 9 in the cell above the advancing sapling, 1/7 per random tick;
bone meal 45% per application, ignores light — oak_sapling.md §1.4).
What differs is the tree attempt:

- **Four pale oak saplings in a 2×2 square are mandatory.** A single
  sapling (or 2, or 3, or four in a line/L) never grows, with or without
  bone meal. Mixed species in the square do not count — all four must be
  pale oak `[verify mixed-square rejection is explicit in code vs
  emergent from same-block check]`.
- The advance that triggers growth can come from **any one** of the four;
  the other three saplings' stages do not need to be 1. Bone-mealing one
  member of a valid square is the normal player action. All four sapling
  cells are consumed and become the 2×2 trunk base.
- Bone meal on a lone/incomplete sapling: stage still advances 0→1 on a
  successful 45% roll; at stage 1 the tree attempt fails. Whether the
  bone meal is consumed on a failed attempt follows the generic rule
  (consumed on success roll) `[verify]`.
- **Clearance** (Wiki "Pale Oak", exact): a **3×3 column of unobstructed
  space at least 7 blocks above the sapling** (8 including the sapling
  layer), **centred on the northwestern sapling** of the four;
  additionally a **5×5 column without obstruction for the next 3 layers**
  of the tree's final height. **No horizontal clearance is needed at the
  base** — saplings planted in a 2×2 hole 1 block deep still grow. This
  asymmetry (base enclosed OK, canopy volume strict, NW-anchored) must be
  implemented as stated, not approximated as a symmetric box: tree farms
  rely on the hole trick, and NW anchoring decides which neighbouring
  builds block growth.
- Expected time: same advance economics as oak (~16 min mean for two
  advances in full light), but four saplings random-tick independently,
  so the first of four to complete two advances triggers growth —
  mean time-to-tree for a planted square is shorter than a lone oak's
  `[do not quote a number without simulating the min-of-4 geometric;
  flag for test design]`. Light gate is per advancing sapling (cell
  above it), so shading one member does not block the other three.

### 1.5 The grown tree — and what it must NOT contain

Shape: dark-oak-class tree — 2×2 trunk, irregular branch logs connected
to the trunk, similar canopy shape (Wiki; snapshot writeup: "same log and
leaf placements" as dark oak). Trunk height / branch / canopy parameters
are configured-feature data, **not in the minecraft-data dump**
`[verify against Mojang worldgen data before locking numbers; dark oak
parameters are the starting hypothesis, not a fact]`. Leaves are
`pale_oak_leaves` (28 states, distance/persistent/waterlogged, data id
95): **not biome-tinted** (pre-coloured grey; Wiki leaves table: pale oak
leaves are not coloured, unlike oak) — so the mesher tint path must NOT
apply foliage tint to them, the opposite clone-trap from oak. Support
blocks under the trunk convert to dirt on growth `[verify which of the
four supports convert, shared rule]`. No bee nest (that is oak/birch/
cherry only, Wiki "Sapling").

**Decorations are worldgen-only. Sapling-grown trees grow "without any
decorations" (Wiki history, 1.21.4).** Explicitly:

| Decoration | Natural pale garden tree | Sapling-grown tree |
|---|---|---|
| Creaking heart | **20% chance** per tree, placed in place of a random log completely surrounded by `#logs` on all sides; attempt fails if no such log exists (Wiki + snapshot writeup) | **never** |
| Pale hanging moss | rolled per block: each log 40% hanging moss below (air permitting) and/or pale moss carpet above; each leaf 15% hanging moss below; each additional hanging block in a strand 50% to continue, no length limit (24w40a writeup `[verify still current in 26.1]`) | **never** |
| Pale moss ground patch | 80% chance to simulate bone-mealing a pale moss block below a random lowest log → pale moss / carpet / short+tall grass around the base (24w40a writeup `[verify current]`) | **never** |
| Eyeblossom | **not a tree decoration at all** — ground flower generating on grass blocks / pale moss blocks in the pale garden biome (and abandoned camps); closed by day, open at night; bone-mealing grass **in the biome** can sprout more (JE 15×5×15 area) | **never** (and growing a pale oak outside the biome must not sprout eyeblossoms around it) |

Consequence for architecture: the tree-shape generator needs a
**decorated vs plain** mode (or decorations as a separate worldgen pass
over the placed tree), with sapling growth hard-wired to plain. If
terrain pale garden generation and sapling growth share one placer
(oak_sapling.md §4 step 4 recommendation), the decoration rolls must be
parameters the sapling caller cannot enable — a boolean defaulting true
is exactly how a creaking-heart farm ships by accident. Creaking heart
itself (18 states: axis × creaking_heart_state × natural, data id 199)
and the creaking mob are their own rows/systems; this sapling only needs
the guarantee of absence. Note the heart's `natural` state exists
precisely to distinguish worldgen hearts — further evidence growth must
never place one.

### 1.6 Obtaining: leaves loot and other sources

- **Pale oak leaves** (decay or broken without shears/Silk Touch):
  sapling **5%** (1/20), Fortune I/II/III → 6.25% / 8.33% / 10%
  (1/16, 1/12, 1/10); sticks 1–2 at 2% (Fortune 1/45, 1/40, 1/30);
  **no apple** — apples are oak + dark oak leaves only (Wiki leaves
  table). Clone trap: copying the oak loot arm verbatim
  (`zc-items/src/lib.rs:405-408` rolls sapling/stick/apple for
  `zc:oak_leaves*`) would give pale oak an apple drop it must not have.
  Loot must be species-parameterised (sapling key, apple yes/no) before
  the second leaves species lands.
- **Wandering trader** sells pale oak saplings (and eyeblossoms) —
  trading system scope, no trader exists.
- No structure loot known `[verify]`; pale garden has no generated
  structure with sapling chests (abandoned camps are a Bedrock/variant
  feature per Wiki eyeblossom text — check JE status before relying).
- Bootstrap problem (design-relevant): because growth needs **four**
  saplings and leaves return 5% each, a player needs a whole natural
  tree's canopy (~80+ leaves for 4 saplings expected) to start the loop.
  Survival obtainability therefore depends on the pale garden biome
  existing; creative/give-first shipping is an owner call (§6), same
  question as jungle/acacia saplings.

### 1.7 Breaking, drops, interactions

Shared sapling rules (oak_sapling.md §1.5–1.6): hardness 0 instant break,
drops itself ×1 always (data `drops: [56]`), support-pop/water/piston
drop the item, explosion drop-decay applies, shears/Fortune/Silk
irrelevant on the sapling itself. Potted variant exists
(`potted_pale_oak_sapling`, data id 420, drops pot + sapling) — pot
system scope. Composter 30%, fuel 100 ticks (§1.1). Enderman-holdable:
no `[verify generic]`. Observer sees stage change and growth. No
collision; does not slow movement. Falling-leaf particles belong to
pale_oak_leaves, not the sapling.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | **No pale oak sapling row.** `BUILTIN_COUNT = 179` (`zc-registry/src/builtin.rs:11`); grep `pale_oak` in `crates/` hits only the `PLANKS` group key. No log family, no leaves, no pale moss, no creaking heart, no eyeblossom rows either. |
| Item | **Does not exist** (unlike oak's material row). Needs a new append-only item id, `block_item` from birth. |
| Planks (only pale presence) | `zc:pale_oak_planks` is listed in `PLANKS` (`zc-items/src/lib.rs:459`) ahead of its block landing (wave 6) — crafting group already anticipates the species; sapling has no equivalent pre-seed and needs none. |
| Shape/meshing | No cross geometry: `BlockShape` is Empty/FullCube/SlabBottom/SlabTop/NonFull (`zc-registry/src/lib.rs:132-142`), mesher emits boxes only. Shared blocker, oak_sapling.md §5 B1. |
| Tile/atlas | No tile bundled. Faithful `pale_oak_sapling.png` verified in both local refs (f32 32×32, ~41% opaque, pre-coloured grey-brown, no tint; f64 64×64). `BUILTIN_TILE_COUNT = 62`/64 (`zc-meshing/src/tiles.rs:9`) — this tile fits only if it lands before the log/leaves tiles; realistically atlas growth gates the species. |
| Support predicate | Does not exist (oak_sapling.md §2). Pale-moss support additionally needs the pale_moss_block row. |
| Growth/tree gen | No runtime tree generation; terrain placer is oak-only, generation-time (`zc-terrain/src/features.rs`). No 2×2 detection, no NW-anchored clearance check, no dark-oak-class shape, no decorated/plain distinction (no decorations exist at all — absence is currently correct by default and must stay correct for the growth path when worldgen decorations arrive). |
| Leaves loot | Oak-hardcoded arm (`zc-items/src/lib.rs:386-408`): sapling 5% / sticks 2% / apple 0.5%, keyed on `zc:oak_leaves` prefix. Pale leaves would fall through to schema drop unless parameterised — and must not inherit the apple. |
| Biome/worldgen | 5 biomes (Ocean/Plains/Forest/Desert/RockyHills, `zc-terrain/src/config.rs:10-20`); no pale garden, no dark forest, no eyeblossom/moss ground cover, no creaking. Sapling has **no survival source** until pale garden + pale leaves exist. |
| Bone meal / composter / furnace | None exist (oak_sapling.md §2); fuel 100 and compost 30% are data to record on the item row for when those systems land. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems. Shared-system gaps
(cross geometry, support, pop drops, bone meal) are in oak_sapling.md
§3 and not repeated; below are this row's own gaps plus species deltas.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block + item existence | 2 states, placeable, stack 64 | neither exists | **H** |
| 2 | 2×2 mandatory growth | lone sapling never grows; four in square grow 2×2-trunk tree; any member's advance triggers | no sapling, no 2×2 logic anywhere (dark oak will need the same) | **H** |
| 3 | Clearance geometry | 3×3×7 above, NW-anchored, + 5×5 top 3 layers, base may be enclosed (hole trick) | no clearance concept in any placer | **H** |
| 4 | Grown tree contents | pale log 2×2 trunk + branches, pale leaves, **no heart/moss/eyeblossom** | no pale log/leaves rows; decoration-absence must be designed in before worldgen adds decorations | **H** (trap) |
| 5 | Leaves → sapling loop | pale leaves drop sapling 5% (Fortune table), sticks 2%, **no apple** | loot arm oak-only and apple-including; pale leaves absent | **H** |
| 6 | Leaf tint | pale leaves untinted (pre-coloured grey) | tint machinery exists for oak; wrong-species tint is the clone trap | M |
| 7 | Support set | shared whitelist **+ pale moss block**; no biome/moss requirement | no predicate; pale moss row absent | M |
| 8 | Survival source | pale garden trees → leaves → 4 saplings; wandering trader | no pale garden biome, no trader; creative-only until then | **H** for `--` |
| 9 | Stage machine | stage 0/1, lone sapling parks at stage 1, completing square later works | no row; behaviour must be specified in shared advance fn, not per species | M |
| 10 | Fuel 100 / compost 30% | item metadata | no furnace/composter; record on row (and fix oak file's "not a fuel") | L |
| 11 | Potted variant | `potted_pale_oak_sapling` | no pots | L |
| 12 | Map color / sound / flammability | species values | unverified — do not clone oak/planks numbers | L |

## 4. Parity plan

Dependency order. Shared steps are oak_sapling.md §4 steps 1–2 (cross
geometry; support predicate + placement hook + pop-drop channel) and
step 4's shared tree generator — assumed, not repeated. Allocation
(parent ledger serialises): **2 state ids, 1 tile id, 1 item id** for
this row; prerequisites pale log family 12 states / leaves 28 states /
their tiles land under their own rows (species descriptor decision from
pale_oak_wood.md applies — do not clone oak helpers a second time).

### Step 1 — Species rows the sapling connects (log family + leaves)

Pale oak log family and leaves per their analyses, via the species
descriptor: leaves untinted, distance maintenance anchored on any
`#logs` member, loot parameterised per species (sapling key
`zc:pale_oak_sapling`, apple = false, sticks 2%, sapling 5% + Fortune
denominators recorded). Without these the sapling can neither be
obtained nor grow into anything; shipping the sapling row before them
is a decorative cross that can never complete its loop.

### Step 2 — Sapling row + tile + item

Two appended states, keys `zc:pale_oak_sapling` (stage 0) and
`zc:pale_oak_sapling/stage1` (encoded-key convention, leaves precedent),
species-parameterised stage accessors shared with oak. Row: opacity 0,
emission 0, Cutout, `BlockShape::Cross`, has_collision false, hardness
0, blast 0, push Destroy, random_tick true, replaceable false, drop
`Some("zc:pale_oak_sapling")`, spawn_surface false, sight_opaque false;
map_color/sound/flammability only once verified (§1.1 flags — leave
explicit TODO values rather than cloned oak numbers, or verify first).
Tile: append `pale_oak_sapling`, copy Faithful f32/f64 PNGs into both
packs + pack.toml (credit already in pack headers), no tint entry.
Item: new `block_item` with fuel 100 recorded. Creative inventory hides
stage-1 state. Support whitelist gains pale_moss_block when that row
lands (shared set, §1.3).

### Step 3 — 2×2 growth in the shared advance function

Species descriptor gains a growth-form field (single vs 2×2; dark oak
and pale oak are the 2×2 members, spruce/jungle optional-2×2 mega is a
different form — do not conflate). On a stage-1 advance for a 2×2
species: search the four possible squares containing the advancing
sapling for three other same-species saplings (any stage); none →
fail, stay stage 1, no edits. Found → NW corner is the anchor; run the
exact clearance check (3×3 column 7 above the sapling layer centred on
NW, 5×5 for the top 3 layers, base layer exempt); obstructed → fail,
all four stay. Clear → generate the dark-oak-class shape (parameters
from Mojang feature data or explicitly statistical, owner call shared
with oak_sapling.md §6.1) in **plain mode**: log + leaves placements
only, decoration pass not invoked and not reachable from this caller
(type-level or separate-function separation preferred over a bool).
Consume all four sapling cells into the trunk base; convert supports
under trunk to dirt per shared rule. Edit volume is larger than oak
(2×2 trunk + wide canopy, likely 100–250 edits `[estimate]`) — the
growth edit cap from oak_sapling.md §5 B4 must be sized/asserted for
2×2 trees, and neighbour-wakeup dedup verified, before this lands.
Determinism: caller-seeded RNG only, replay-identical shape.

### Step 4 — Worldgen decorations stay worldgen (when pale garden lands)

Pale garden biome + natural pale oaks are terrain scope, but the
contract is set here: natural trees may roll creaking heart (20%,
fully-surrounded-log placement), hanging moss / moss carpet strands,
and the 80% moss-patch simulation; eyeblossoms generate as biome ground
cover on grass/pale moss and via bone-mealing grass in-biome — none of
these code paths may be reachable from sapling growth, and a regression
test (§Tests) pins that. Creaking heart/mob/resin are separate rows.

### Step 5 — Bone meal interaction

Shared bone meal (oak_sapling.md §4 step 5): usable on any member of a
valid square, 45% advance, ignores light; on a lone sapling it advances
stage but cannot force a tree — UI/feedback parity is just "nothing
happens", matching JE. No eyeblossom/moss side effects from bone-mealing
the sapling (those belong to bone-mealing grass/pale moss blocks).

### Tests (exact assertions)

Registry: 2 states, stage accessors round-trip, props exact (blast 0,
push Destroy, random_tick, drop self, opacity 0, fuel 100 on item).
Meshing: cross emits 2 quads, sapling tile, no tint flag; pale leaves
emit no tint flag (contrast oak leaves tinted). Placement: on
dirt/grass/coarse/podzol succeeds today, on pale moss succeeds once
that row lands, on stone/sand/planks refused; support break pops +
drops exactly 1 sapling item. Growth negatives (the core of this row):
lone sapling, forced RNG, 1000 advances at light 15 → stage 1, zero
tree edits, sapling intact; 2-in-line, 3-in-L, 4-in-line, mixed
3 pale + 1 oak square → no growth; bone meal ×100 on lone stage-1
sapling → no tree. Growth positives: valid 2×2, advance from each of
the four positions in turn (fresh world each) → tree grows, all four
cells become trunk logs, trunk is 2×2 pale log axis-y, canopy leaves
non-persistent distance ≤6, supports converted per rule; other three
saplings at stage 0 still grows. Clearance: stone at NW-anchored 3×3
column edge 7 above → fail, all four remain; stone in 5×5 top layers →
fail; solid ring enclosing the sapling layer (2×2 hole 1 deep) →
**grows**; obstruction outside NW column but inside a symmetric-box
approximation → grows (pins anchoring). Decoration absence: grow 200
trees with varied seeds → zero creaking_heart, zero pale_hanging_moss,
zero pale_moss_carpet/block, zero eyeblossom in edit sets (assert by
state key, so it holds even before those rows exist — edit set contains
only log/leaves/dirt-conversion keys). Loot: pale leaves decay/break
rolls — sapling 5% boundary rolls exact, sticks 2%, apple never in
10k forced rolls; oak leaves still roll apple (parameterisation did not
break oak). Determinism: same seed + same square → identical edit set
hash; edit count ≤ growth cap. Save/replay: stage-1 lone sapling and a
grown tree round-trip.

## 5. Architecture blockers

### B1. Shared sapling systems (cross, support, pop drops, runtime trees)

Inherited in full from oak_sapling.md §5 B1–B4. Pale oak adds nothing
new here except urgency ordering: it is behind oak/spruce/birch/jungle/
acacia/cherry/dark_oak in BLOCK-LIST, so by its turn these should exist;
if they do not, this row cannot ship alone.

### B2. Growth-form descriptor (single vs mandatory-2×2 vs optional-mega)

Three distinct forms exist across species: single-only (oak, birch,
acacia, cherry), mandatory 2×2 (dark oak, pale oak), optional 2×2 mega
with single fallback (spruce, jungle). A boolean `needs_2x2` cannot
express the third; a per-species match in the advance function will
drift. The species descriptor (already forced by pale_oak_wood.md for
logs, and by leaves loot/tint here) needs a growth-form enum plus
clearance profile (NW-anchored 3×3/5×5 for mandatory-2×2 vs single
profiles). Decide once, with dark_oak_sapling analysis as the other
mandatory-2×2 consumer — pale oak should not invent its own shape.

### B3. Decorated-vs-plain tree generation boundary

Worldgen pale oaks carry heart/moss/patch decorations; grown trees must
not (§1.5). If one placer serves terrain and behavior (recommended in
oak_sapling.md), decorations must be a separate pass or a mode the
behavior caller cannot select — otherwise the first pale-garden terrain
work silently makes sapling trees spawn creaking hearts. Same boundary
pattern will recur (jungle cocoa/vines, spruce podzol conversion is the
opposite case: growth *does* convert — so the rule is per-decoration
data, not "growth never decorates"). Owner-visible gameplay difference;
pin with the §Tests absence assertions.

### B4. Species-parameterised leaves loot + tint

Oak loot arm is prefix-matched and apple-including; pale leaves need
apple=false and their own sapling key, and untinted rendering. Second
leaves species is where parameterisation pays; cloning the arm per
species repeats the map-colour drift the planks waves flagged.

### B5. No survival source without pale garden; atlas headroom

`--` requires obtainability: pale garden biome (dark-forest variant,
dense canopy, moss/eyeblossom ground cover, creaking hearts) is a large
terrain feature, or wandering-trader trades. Until then this is
creative/give-only, and the 4-sapling bootstrap (§1.6) makes even a
future trader source slow. Atlas 62/64: sapling + log family + leaves
tiles overflow — atlas growth (grid + tint-mask widening) is a hard
prerequisite for the species as a whole.

### Non-blockers checked

Random-tick dispatch + seeded RNG + sky-darkening (wired); light queries
and grass brightness-above helper; items/loot/item-drop machinery (needs
parameterisation, B4); piston Destroy classification props-driven;
hardness-0 mining path; Faithful tile present both resolutions,
pre-coloured, cutout; `PLANKS` group already lists pale oak planks so
grown-tree wood feeds existing crafting once log→planks recipe lands
with the log family; u16 state space ample.

## 6. Open questions for owner

1. **Sequencing**: land pale oak as a full species bundle (log family +
   leaves + sapling + 2×2 growth) in one wave, or row-by-row in
   BLOCK-LIST order knowing the sapling is inert until its prerequisites
   exist? Recommendation: bundle — the loop is the unit of parity.
2. **`--` scope**: does `--` require the pale garden biome (survival
   source + decorated natural trees), or is creative-obtainable +
   exact growth parity enough, with biome tracked separately?
   Recommendation: biome required for `--`, consistent with
   jungle/acacia sapling analyses; row can ship earlier unmarked.
3. **Tree-shape fidelity**: Mojang configured-feature parameters for the
   dark-oak-class shape (shared decision, oak_sapling.md §6.1) — pale
   oak inherits whatever is decided; do not accept "same as dark oak"
   from the snapshot writeup as final without the data pull.
4. **Decoration boundary design**: separate worldgen decoration pass
   (recommended) vs mode parameter on the shared placer?
5. **Unverified metadata**: map color, sound group, flammability odds,
   outline box, support-tag membership (pale moss), bone-meal
   consumption on failed lone attempt, support-conversion set — verify
   against Mojang data/Wiki infobox before the row lands, or land with
   flagged placeholders? Recommendation: verify; these are one lookup
   each and placeholders become permanent by inertia.
6. **Fuel reconciliation**: confirm sapling fuel = 100 ticks for all
   species and correct oak_sapling.md §1.1 in the same pass.

## 7. Size estimate

Sapling-specific: row/tile/item XS; 2×2 detection + NW clearance S
(given shared advance function and descriptor). Prerequisites: shared
sapling systems M+M+M (oak_sapling.md §7, paid once for all species),
pale log family + leaves via descriptor S–M, leaves loot/tint
parameterisation S, atlas growth M (due regardless), dark-oak-class
tree shape M (shared with dark oak). Pale garden biome + decorations +
creaking heart/mob: L, separate programme — required for `--` under the
recommendation above, not for the growth loop itself. The row's real
risk is not size but the negative spec: a grown tree that incorrectly
contains a heart or moss is a parity failure players will find
immediately, hence the absence tests are the deliverable's core.
