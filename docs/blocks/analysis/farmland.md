# farmland — deep analysis and exact-parity plan

Block: `minecraft:farmland` → ZaCraftntion `zc:farmland/m0..m7`,
states **650–657** (moisture 0–7), tiles **188** dry / **189**
moist. Analysed at HEAD `bb0fa05` (registry 674 states, tiles
206/256; landed wave 24). Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (block/item rows read directly),
Minecraft Wiki `Farmland` and hoe pages (hydration, decay,
trampling, tilling). Conflict order: official > structured dump
> Wiki. The dump carries no behaviour, map colour, or tilling
data, so those are Wiki-sourced.

## 0. Verdict in one paragraph

The moisture skeleton is right and the random-tick hydration
algorithm is recognisably Minecraft's, but farmland is not yet
survival-reachable or physically correct. **Physics never got
the farmland box**: meshing uses the exact full-footprint
15/16-high extents, while `zc-physics::non_full_shape` has no
farmland arm and falls back to a centred 8/16 cube
(`[4/16,4/16,4/16]..[12/16,12/16,12/16]`), so collision and
raycast targeting are both wrong — entities sink into / fall
past the outer half of the block and the visible top rim cannot
be targeted. **Hoe tilling does not exist** (hoe items exist;
the only tool-use-on-block in the tree is viewer-side axe
stripping), so in Survival farmland can only be creative-placed,
and there is **no `zc:farmland` item row** for `/give`/pick-block
while Creative inventory lists all eight moisture variants as
separate entries. **Trampling does not exist** — no landing hook
for player or mobs — and neither do rain hydration, solid-block
cover conversion, piston-head/down conversion, or crop drops on
decay (wheat above reverted farmland pops lootless). Map colour
is **34** (brown clone) vs Minecraft **10 DIRT**. What is exact:
eight moisture states, 0.6/0.6, shovel, gravel sound, dirt drop,
15/16 meshed box, dry/moist top tiles at moisture 7, spawn
surface false, redstone non-conductor, water scan geometry
(±4 horizontal incl. diagonals, same level or one above), and
the decrement/revert ladder shape. `--` held until physics box +
tilling + trample land; rain/weather and village generation are
recorded system deferrals (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids:
block id 208 (26.1) / 207 (1.21.11), **8 states** from the single
property `moisture` 0–7 (26.1 states 5319–5326, default =
moisture 0; 1.21.11 states 5118–5125), hardness **0.6**,
resistance **0.6**, filterLight **0**, emitLight 0, transparent
false in the dump, material `mineable/shovel`, stack 64,
renewable. Item row exists (26.1 item id 334, stack 64) but is
**not survival-obtainable**: commands, Creative inventory, or
Creative pick-block only; mining (even Silk Touch) drops
**1 dirt**.

Wiki infobox: Java transparent **Partial (blocks light)**,
flammable No but **catches fire from lava** (block yes, item
no), **map colour 10 DIRT**, note-block instrument default
harp, sound type **gravel**. Shape is a **15/16-high** partial
block with full footprint; mobs cannot spawn on it; wall-mounted
blocks (ladder, torch) cannot attach to its sides. Java light
propagation is shape-aware for farmland (directional opacity —
the inset top face lets light spread differently than a full
cube; exact per-direction table [verify against Mojang light
engine before encoding]).

Textures: dry top for moisture 0–6, darker moist top only at
moisture 7; sides/bottom are dirt texture.

### 1.2 Creation (hoe tilling)

- Hoe use on **dirt, grass block, or dirt path** → farmland
  `moisture=0`, 1 durability, `item.hoe.till` sound, instant
  regardless of hoe material. Clicking the bottom face does not
  till [verify face rule against decompiled HoeItem].
- The cell **above must be empty** — snow layer, torch, or any
  plant on top refuses, even plants that could sit on farmland.
- Hoe on **coarse dirt or rooted dirt** → plain dirt first
  (rooted also yields a hanging roots item); second use tills.
  Two-pass, never direct.
- **Podzol and mycelium cannot be tilled** at all (negative
  rule; shovel→dirt path→hoe is the podzol workaround).
- Snowy grass block state: tillable as grass block when the
  above cell is empty [verify].

### 1.3 Hydration and moisture ladder (random tick)

On random tick, exactly one branch:

1. **Water near or rain falling on the cell above** →
   moisture becomes **7** (jump straight to max, no gradual
   wetting). Water qualifies within **±4 blocks horizontally
   including diagonals**, at **farmland level or one above**;
   intervening blocks irrelevant; flowing = still; contained
   water in waterlogged blocks counts.
2. Else if moisture > 0 → **moisture − 1**.
3. Else (moisture 0, dry) → **reverts to dirt unless a crop is
   planted above**. A planted crop holds dry farmland at 0
   indefinitely (dry farming is legal, just slower).

Rain hydration needs actual rainfall at the position (biome
precipitation, sky access) — it is the weather system, not a
timer. Moisture 7 is "hydrated": moist texture and the crop
growth bonus (hydrated farmland contributes triple the growth
points of dry in the crop growth-speed formula; exact formula
belongs to the wheat/crop analysis — farmland's contract is
only that moisture 7 vs <7 is observable by the crop above and
its 3×3 neighbourhood).

### 1.4 Decay / reversion (immediate, any moisture)

Farmland becomes dirt regardless of hydration when:

- **Trampled**: player/mob jumps or falls onto it, chance =
  **fall height in blocks − 0.5** (clamped to [0,1]; a plain
  jump ≈ 75%). Walking never tramples. Player tramples even in
  Adventure; mob trampling requires `mobGriefing`; Java mobs
  with volume **< 0.512 blocks³** (chickens, rabbits, cats,
  wolves, foxes, baby mobs, small slimes, …) cannot trample.
- A **piston arm extends over** it, or a piston **pushes it
  down**. (Sideways/upward piston movement moves farmland
  intact — sticky-piston farm harvesters rely on this.)
- A **solid block covers its top** (grown tree trunk, pumpkin/
  melon fruit appearing, placed solid block).
- An **enderman teleports** directly on top.
- Ravager stepping destroys crops but does **not** revert the
  farmland (special case).

When farmland decays/reverts, **crops above drop as items as if
harvested** (age-appropriate loot), they do not vanish.

### 1.5 Support identity

Farmland is the required soil for wheat seeds, carrots,
potatoes, beetroot seeds, melon/pumpkin stems, torchflower
seeds, pitcher pods. It also supports saplings, ferns, grass,
flowers, azaleas, bushes, dead bushes, sweet berry bushes,
pink petals etc. It does **not** support mushrooms, sugar cane,
bamboo, twisting vines, or cacti. Natural generation: village
farm plots and woodland-mansion rooms.

## 2. Current ZaCraftntion state

### 2.1 What is exact

- States 650–657 = moisture 0–7, `farmland_moisture()` helper;
  keys `zc:farmland/m0..m7`.
- `farmland_def`: hardness 0.6, `NonFull`, shovel, collision on;
  props arm: blast 0.6, gravel sound, `random_tick = true`,
  drop `zc:dirt`. No harvest gate (hand drops dirt, shovel is
  speed only — matches Minecraft).
- Meshing: `FARMLAND_EXTENTS` full footprint × 15/16, top tile
  dry 188 / moist 189 at moisture 7 only, dirt sides. Faithful
  tiles present in both packs.
- `spawn_surface` false (NonFull default) and redstone
  non-conductor (conductor requires full cube) — both correct
  by construction.
- Random tick (`random_tick_farmland`, zc-behavior): scan
  dx,dz ∈ −4..=4, dy ∈ 0..=1 for `FluidKind::Water`; hydrated →
  657; else moisture−1; else revert to dirt if no wheat above.
  Geometry and ladder shape match §1.3.
- Wheat placement gate requires farmland below; wheat support
  pop checks farmland (`step_ground_plant`).

### 2.2 What is wrong

1. **Physics box missing (visible, H).** `zc-physics`
   `non_full_shape` has torch/lantern/lever/wire arms but no
   farmland arm, so collision **and** targeting use the centred
   8/16 fallback cube. Standing on farmland, the player is
   supported only over the middle half and sinks 4/16 below the
   visible surface at centre; at edges they fall through the
   visible block. Raycast misses the outer rim/top edge. This
   is the duplicated-extents drift class: meshing and physics
   each own a table and only one was updated.
2. **Map colour 34 vs 10 DIRT** (XS). Same brown-clone class as
   dead bush (fixed to 13) and bricks (45→28).
3. **Creative inventory floods variants**: the UI filter hides
   leaves/log/sapling variants semantically but has no farmland
   rule, so all of m0–m7 list separately; Minecraft shows one
   farmland entry (moisture 0).
4. **No item row**: `zc:farmland` is absent from `ITEMS`, so
   `/give farmland` cannot resolve and pick-block has no item
   identity, despite the dump item existing. (Wave-16 guard
   covers log forms + recipe keys, not this.)
5. **Support predicate stale**: `sapling_can_survive_on` still
   excludes farmland (comment says "join when those blocks
   land" — it landed). Saplings, grass, ferns, flowers cannot
   be placed on farmland and pop if support becomes farmland;
   Minecraft allows all of them (§1.5).
6. **Hydration scan misses contained water**: only
   `fluid_kind == Water` states count; waterlogged leaves
   (w1) and mangrove roots (309) do not hydrate. Minecraft
   counts contained water.
7. **Reversion crop check is wheat-only**: `wheat_age(above)`
   is the whole "planted" test. Correct for today's crop set,
   but the predicate must become a crop-tag check before
   carrot/potato/stem waves, or those crops' soil reverts
   under them.
8. **Face occlusion / light**: `face_occlusion = ALL` +
   opacity 15 treats farmland as a full cube for culling and
   light. Neighbour faces behind the 1/16 top inset get culled
   (visible strip missing against a taller neighbour), and
   Java's directional light behaviour is unrepresented. Scalar
   opacity cannot express it; needs the shape-aware light pass
   or a documented deviation.
9. **Zero tests name farmland** — how the physics-box omission
   shipped green.

### 2.3 What is absent (systems)

- **Hoe tilling** (§1.2 entirely): no use-on-block seam in sim;
  viewer intercepts axe-strip only, Survival-only, and Creative
  strip is already a known bug. Dirt path and rooted dirt
  blocks absent; coarse dirt exists but cannot be hoed to dirt.
  Until this lands farmland is creative-only and the whole
  farming loop is unreachable in Survival.
- **Trampling** (§1.4): entities track `fall_distance` and the
  player sim knows landing, but nothing reports
  fall-onto-block to behavior; no volume exemption, no
  mobGriefing gamerule, no crop-drop-on-decay channel
  (wheat pops lootless when its farmland reverts).
- **Rain/weather**: no weather system, so rain hydration is
  unrepresentable; random tick has no weather input.
- **Cover/piston conversion**: placing a solid block on
  farmland, piston head extending over it, or pushing it down
  leaves farmland intact; neighbor-changed has no farmland arm.
  Enderman/ravager do not exist.
- **Crop growth moisture consumer**: wheat growth is a flat
  1/4 roll at light ≥ 9; moisture (own + 3×3 neighbourhood)
  has no effect, so hydration is currently cosmetic + reversion
  timing only.
- **Generation**: no villages/mansions; terrain emits no
  farmland.
- Fire-from-lava identity unrepresented (no fire engine;
  flammability 0/0 is correct data, lava ignition is the
  missing bit — same schema gap as poppy).

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Physics collision/targeting fallback cube | H | XS (one arm + pin) |
| 2 | Hoe tilling / use-on-block seam absent | H | M (shared seam) |
| 3 | Trampling + crop drop on decay absent | H | M (landing hook) |
| 4 | Map colour 34 → 10 | L | XS |
| 5 | No item row; Creative lists 8 variants | M | XS |
| 6 | Support predicate excludes farmland | M | XS |
| 7 | Waterlogged contained water doesn't hydrate | L | XS |
| 8 | Solid-cover / piston conversion absent | M | S (neighbor arm) |
| 9 | Rain hydration (no weather) | M | system |
| 10 | Moisture ignored by crop growth | M | with wheat formula |
| 11 | Face occlusion / directional light | L | schema/light pass |
| 12 | Village/mansion generation | L | structures |

## 4. Plan (dependency order)

1. **XS data/physics pass** (one commit): farmland arm in
   `zc-physics::non_full_shape` mirroring `FARMLAND_EXTENTS`;
   map colour 10; `zc:farmland` item row (append-only) +
   Creative filter hides m1–m7; add farmland to
   `sapling_can_survive_on` (rename predicate — it is the
   general plant-soil set now); hydration scan counts
   waterlogged states via a registry `contains_water` helper
   (leaves w1, roots 309 today).
2. **Use-on-block seam in zc-sim** (shared with axe strip,
   shovel path, bone meal): held-tool + hit face + above-cell
   context in, edit + durability out; viewer intercept deleted.
   Till table as data: dirt/grass(+snowy)/dirt-path →
   farmland m0; coarse/rooted → dirt (+hanging roots item when
   rooted lands); podzol/mycelium refused; above non-empty
   refused; bottom face refused [verify]. Creative tills at
   no durability (fixes Creative strip by construction).
3. **Landing/trample hook**: player + mob landing reports
   (pos, fall height, entity volume, kind) into behavior;
   chance `clamp(fall − 0.5, 0, 1)` with seeded RNG; volume
   < 0.512 exempt; mobGriefing gamerule when gamerules land;
   conversion drops crop loot via the loot-roll intent channel
   (same channel plant pop/wash needs). Walking and
   step-assist must never trigger — pin both.
4. **Neighbor conversion arm**: solid block above → dirt +
   crop drop; piston head over / push-down conversion in the
   piston step (sideways/up moves stay intact — anti-clone
   pin). Needs the immediate-update seam shared with
   sponge/dispenser, or a documented 1-tick deviation.
5. **Crop-tag predicate** replacing the wheat-only reversion
   check before the next crop wave; wheat growth-speed formula
   consuming moisture (own + neighbourhood) with the wheat
   analysis.
6. **Weather**: rain state + `is_raining_at(pos)` (biome,
   sky access) fed into random tick; until then rain hydration
   is a recorded deferral, not faked with a timer.
7. Generation with structures; directional light with the
   shape-aware lighting pass.

## 5. Test pins

- Physics: collision/targeting extents == meshing extents for
  all 8 states (drift guard across the two tables); stand at
  farmland corner supported at y+15/16.
- Hydration: water at (±4,0,±4) and (±4,+1,±4) hydrates;
  (±5,·,·) and (·,−1,·) do not; flowing water hydrates;
  waterlogged leaves hydrate; moisture jumps 0→7 in one tick.
- Ladder: dry 7→6→…→0 one step per random tick; m0 + wheat
  above stays; m0 bare → dirt; m0 + flower above → dirt
  (flower is not a crop) [verify crop-tag membership].
- Till: dirt/grass/path → m0, 1 durability; coarse → dirt →
  farmland two-pass; podzol/mycelium refused; torch/snow/plant
  above refused; bottom face refused [verify].
- Trample: fall 0.5 → never; fall 1.5 → always; jump ≈ 75%
  (seeded); walking/step-up never; small mob exempt; crop
  drops age loot on conversion.
- Cover/piston: solid above converts + crop drops; piston
  head over converts; push down converts; push sideways moves
  farmland intact with moisture preserved.
- Identity: map colour 10; drop dirt by hand/shovel/Silk;
  Creative one entry; `/give farmland` resolves; sapling and
  flower place and survive on farmland; mushroom refused
  [when mushroom support is gated].

## 6. Owner questions

1. `--` criteria: after physics + tilling + trample (recommended)
   with rain/generation/light as named deferrals, or held for
   the full farming loop (weather + growth formula)?
2. Use-on-block seam now as its own wave (unblocks till, path,
   strip-in-Creative, bone meal, brush) vs another viewer
   intercept for hoe only (not recommended — third intercept)?
3. Wiki values accepted for map colour / trample chance /
   volume threshold, or Mojang data pull first for the
   [verify] items (till face rule, directional light table,
   crop-tag membership)?
