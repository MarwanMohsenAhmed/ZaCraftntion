# Dirt — Deep Analysis & Parity Plan

Block: `minecraft:dirt` → ZaCraftntion `zc:dirt` (state id **2**, already allocated).
Sources: minecraft-data 26.1 `blocks.json` (structured values), Minecraft Wiki
`Dirt`, `Grass Block`, `Dirt Path`, `Block transformer definition` (behavior
semantics), our code as cited. Target semantics: Java Edition.

**Verdict up front:** dirt itself is one of the simplest blocks in the game —
one state, full opaque cube, no gravity, no ticking of its own. Our numeric
core already matches exactly. Everything missing is *around* dirt: the blocks
it converts to/from (farmland, dirt path, coarse/rooted dirt, podzol,
mycelium, mud — none exist yet), the item/tool system that performs those
conversions (hoe/shovel use, drops), and grass/mycelium spread *onto* dirt
(random-tick dispatch exists in `zc-sim` but nothing consumes it). Dirt parity
is therefore mostly a dependency-ordering exercise, not a dirt-code exercise.

---

## 1. Minecraft spec

### 1.1 Identity & properties

| Property | Value | Source |
|---|---|---|
| Block id (26.1 data) | 9; single state, protocol state id 10 | blocks.json |
| States / properties | **none** — exactly 1 state. No `snowy`, no facing, no moisture | blocks.json `states: []` |
| Hardness | **0.5** | blocks.json, Wiki |
| Blast resistance | **0.5** | blocks.json `resistance`, Wiki |
| Tool | shovel (`mineable/shovel`); **not required** — hand/any tool breaks it and it still drops | blocks.json, Wiki |
| Requires correct tool | **No** (no `harvestTools` restriction) | blocks.json |
| Drops | itself (`drops: [28]` = dirt item), always, any tool, incl. Silk Touch (same item) | blocks.json, Wiki |
| Transparent | No; full opaque cube | blocks.json |
| Light emission | 0 | blocks.json `emitLight` |
| Light filtering (opacity) | 15 (fully blocks light) | blocks.json `filterLight` |
| Bounding / collision / selection box | full 1×1×1 cube (`boundingBox: "block"`) | blocks.json |
| Flammable | No; does not catch fire from lava | Wiki infobox |
| Gravity / falling | **No** — dirt floats; only sand/gravel/concrete-powder family falls | Wiki (absence from falling-block list; verified) |
| Piston push reaction | Normal — pushable and pullable by sticky piston, counts toward the 12-block limit | Wiki piston rules (default reaction) |
| Friction | 0.6 (default for almost all blocks; only ice family / slime / honey differ) | Wiki `Block` properties |
| Speed / jump factor | 1.0 / 1.0 (defaults; soul sand, honey differ) | Wiki |
| Map color | 10 `DIRT`, base RGB (151, 109, 77) | Wiki infobox |
| Note-block instrument | default (harp) — dirt is not a special instrument block | Wiki infobox |
| Sound group | `gravel` sound type: break/place vol 1.0 pitch 0.8, hit vol 0.25 pitch 0.5, fall vol 0.5 pitch 0.75, step vol 0.15 pitch 1.0, attenuation 16 | Wiki Dirt §Sounds (JE) |
| Stack size (item) | 64 | blocks.json |
| Renewable | Yes (coarse-dirt tilling loop, moss/azalea, farmland/path reversion) | Wiki |

### 1.2 Breaking times (Java, seconds, no enchantments/effects)

Hardness 0.5, correct-tool class shovel, no tier requirement:

| Hand | Wood shovel | Stone | Copper | Iron | Diamond | Netherite | Gold |
|---|---|---|---|---|---|---|---|
| 0.75 | 0.4 | 0.2 | 0.15 | 0.15 | 0.1 | 0.1 | 0.1 |

(Wiki Dirt breaking table.) Formula behind it: damage per tick =
tool speed / hardness / 30 (correct tool) or / 100 (wrong tool); hand speed 1.
Dirt drops regardless — wrong tool only costs time, never the drop.

### 1.3 Conversions INTO dirt (other blocks becoming dirt)

1. **Grass block / mycelium / podzol mined without Silk Touch** → drops dirt
   item (block itself is gone; this is a loot rule, not a conversion).
2. **Grass block death**: on random tick, if light directly above ≤ 4
   (opaque cover, or transparent cover that drops light that far, e.g.
   water), grass block → dirt. Sheep eating a grass block also → dirt.
3. **Farmland reversion** → dirt when: a mob/player jumps or falls onto it
   (trampling, with probability rules on the farmland side), a solid block is
   placed above it, or it is dry (moisture 0), unplanted, and no water within
   4 blocks horizontally (same level or one above) on random tick.
4. **Dirt path** → dirt immediately when a solid-material block is placed on
   top of it.
5. **Coarse dirt + hoe** (air above, not clicking the bottom face) → dirt.
6. **Rooted dirt + hoe** → dirt + drops 1 hanging roots item (no air-above
   requirement for rooted dirt; loot spawned at clicked face).
7. **Farmland / dirt path mined** → dirt item even with Silk Touch (JE).

### 1.4 Conversions OUT of dirt (using items on dirt)

All are "block transformer" rules (Wiki `Block transformer definition`,
current data-driven form of the old hardcoded hoe/shovel logic). Common
conditions: clicked face must not be `down`; **air directly above** the dirt
(`#air` tag — a torch or snow layer above blocks it); tool loses 1 durability.

1. **Hoe on dirt** → **farmland** (`moisture=0`), sound `item.hoe.till`.
   Dirt is in `#turns_into_farmland` (with grass block, dirt path).
2. **Shovel on dirt** → **dirt path**, sound `item.shovel.flatten`.
   Dirt is in `#turns_into_dirt_path` (with grass, coarse dirt, mycelium,
   podzol, rooted dirt). Dirt path is 15/16 high, hardness/blast 0.65,
   filterLight 0.
3. **Water bottle / splash / lingering water bottle on dirt** → **mud**
   (hardness/blast 0.5, full cube). Splash/lingering converts dirt in the
   splash area.
4. **Crafting**: 2 dirt + 2 gravel (checkerboard) → 4 coarse dirt. Dirt is
   also an ingredient in mud bricks (packed mud), podzol is *not* craftable
   from dirt. (Recipe completeness belongs to the crafting system, listed
   here only so dirt's item identity is pinned.)

### 1.5 Spread onto dirt (the only autonomous behavior targeting dirt)

Dirt never ticks itself; it is the *target* of grass/mycelium random ticks.

**Grass spread** (Wiki `Grass Block` §Spread, JE): when a grass block
receives a random tick:

- Source requirement: light level **≥ 9** in the cell directly above the
  source grass block.
- It makes **4 attempts**; each picks a random offset in a **3×5×3** box:
  dx, dz ∈ {−1, 0, +1}, dy ∈ {−3, −2, −1, 0, +1} relative to the source
  (source sits in the second-from-top layer: spreads 1 up, 3 down — hence
  grass runs downhill faster than uphill).
- A picked cell converts iff it is **dirt** (not coarse dirt, not rooted
  dirt), the cell above it lets light through (not opaque, not a
  light-blocking slab/stair face), and the cell above is **not water, lava,
  or a waterlogged block**. (Other light-filtering blocks such as ice/slime
  do not block spread.) The commonly quoted "light ≥ 4 above the target" is
  the practical consequence of the cover rule, not a separate numeric check
  in current JE code paths described by the Wiki.
- Result: dirt → grass block (`snowy=false`; snowy is then derived from a
  snow layer above by the grass block's own update rules).

**Mycelium spread**: identical mechanics, source light requirement **≥ 9**
above the mycelium (Wiki Dirt: "requires a light level of at least 9" —
note this is stricter than the grass *target* condition; both sources need
9 above themselves).

**Random tick cadence**: default `randomTickSpeed = 3` — per game tick, 3
randomly chosen positions per 16³ section (of loaded chunks near players)
receive a random tick. A given grass block is picked with probability
3/4096 per tick ≈ once per ~68 s on average; spread speed emerges from that.

### 1.6 Generation (where dirt comes from in worldgen)

- Subsoil: under grass surface, dirt layer of varying thickness (commonly
  ~3) bridging grass to stone; ~1,850 dirt per chunk in plains-like biomes.
- Underground **ore blobs**: 7 attempts per chunk, blob size 0–160,
  Y 0–160, replacing stone/granite/andesite/diorite (+ tuff/deepslate in JE).
- Structures: villages, woodland mansions, ancient cities (4 blocks), trail
  ruins, trial-chamber entrances.

### 1.7 Entity / support interactions

- Full solid cube: supports torches, buttons, snow layers, plants. Saplings,
  sugar cane (adjacent water rules apply), mushrooms (light rules apply),
  sweet berries and bamboo can be planted on dirt directly.
- **Enderman-holdable**: endermen can pick up, carry and place dirt; a
  dirt-holding enderman drops the dirt item on death.
- Mob spawning: dirt is a valid spawn floor for hostiles (light rules
  decide); passive animal spawning requires **grass block**, not dirt.
- No redstone interaction: dirt is a normal opaque solid — it conducts
  strong/weak power like stone, can be powered, and a redstone torch/lever/
  wire can sit on it. It does not emit or react.
- Snow: a snow *layer* can rest on dirt; dirt itself has no snowy variant
  (unlike grass/podzol/mycelium). Snowfall does not convert dirt.

---

## 2. ZaCraftntion today

| Aspect | State | Where |
|---|---|---|
| Registry def | `opaque_cube("zc:dirt", 0.5, ToolTag::Shovel)`, id 2, opacity 15, emission 0, full collision — **numerically exact** vs §1.1 core | `crates/zc-registry/src/builtin.rs:363`, const at :17 |
| Audit | basics table: dirt `match` (0.5/0.5, shovel, 15/15, 1 state) | `docs/blocks/basics-audit-table.md:7` |
| Meshing | tile 2 (`DIRT`), all faces; also grass-block bottom face | `crates/zc-meshing/src/tiles.rs:15-16,99,102` |
| Textures | Faithful `dirt.png` present in both packs, 32×32 and 64×64, wired in `pack.toml` | `crates/zc-render/assets/packs/faithful-{32x,64x}/tiles/dirt.png` |
| Terrain | subsoil under grass: soil depth plains/forest 2–4, rocky 2; surface dirt possible; tree trunk converts grass beneath to dirt; **no underground dirt blobs**, no structures | `crates/zc-terrain/src/lib.rs:318-336`, `features.rs:600-608` |
| Behavior | **no dirt logic at all** — no file in `zc-behavior` mentions dirt; falling is sand/gravel only (correct for dirt: it must not fall, and doesn't) | `crates/zc-behavior/src/{falling,fluid,piston,redstone,tnt,command_block}.rs` |
| Piston | dirt is in the generic pushable class (hardness in [0,50) heuristic), pushed/pulled, counts to 12 — matches MC outcome, wrong mechanism (see §5) | `crates/zc-behavior/src/piston.rs:57-85` |
| TNT | destroyed via hardness<50 proxy; dirt blast 0.5 ⇒ destroyed in MC too — right outcome, wrong mechanism | `zc-behavior` tnt (Phase 0 note) |
| Mining | creative instant-break, reach 5, cooldown; no hardness timing, no tool in hand, **no drops, no inventory** — dirt in hotbar is a block id, not an item | `crates/zc-sim/src/interaction.rs:29-51` |
| Use-on-block | right-click = place selected block, or toggle lever. No held-item identity, so hoe/shovel/bottle use cannot be expressed | `crates/zc-sim/src/interaction.rs:66-110` |
| Random ticks | sampler exists (`Sim::next_random_ticks`, default 3/section — MC-matching cadence) but **nothing consumes it**: no grass spread, no grass death | `crates/zc-sim/src/{lib.rs:330-343,rng.rs:76}`; no caller outside sim/tests/bench |
| Related blocks | coarse_dirt, rooted_dirt, podzol, mycelium, farmland, dirt_path, mud: **none exist** in registry (124 states, dirt family = dirt + grass only) | `crates/zc-registry/src/builtin.rs` |
| Schema | BlockDef has no blast_resistance, drops, flammability, friction, push_reaction, sound_group, map_color, random_tick, gravity, support fields (Phase 0 list) | `docs/blocks/PHASE0-FOUNDATION.md` |
| Light read access | world stores sky/block light; `get_sky_light`/`get_block_light` public — behavior (registry+world deps) *can* evaluate spread light rules without new deps | `crates/zc-world/src/world.rs:229,280` |

---

## 3. Gap table

Severity: **B**locker = dirt visibly wrong in normal play; **M**ajor =
missing interaction players will try; **m**inor = numeric/metadata parity;
**—** = already correct.

| Property / behavior | Minecraft | Ours | Sev |
|---|---|---|:---:|
| Hardness 0.5 / shovel / opacity 15 / emission 0 / 1 state / full cube | as §1.1 | identical | — |
| Faithful texture 32+64, all faces | dirt.png | assigned, both packs | — |
| Does not fall | floats | floats (not in falling set) | — |
| Piston push/pull, counts to 12 | normal reaction | same outcome via hardness heuristic | m |
| Blast resistance 0.5 | explicit field | absent; TNT uses hardness proxy (same result for dirt) | m |
| Breaking time by tool (0.75 hand … 0.1 diamond) | timed mining | instant creative break | M |
| Drops itself, any tool | item entity / inventory | no drops, no inventory, no item entities in play | M |
| Hoe → farmland (air above, face ≠ down, 1 durability) | yes | no farmland block, no hoe item, no use action | M |
| Shovel → dirt path (same conditions) | yes | no dirt_path block, no shovel item, no use action | M |
| Water bottle → mud | yes | no mud, no bottles | m |
| Grass spread onto dirt (3×5×3, 4 tries, source light ≥9, cover rules) | yes | sampler exists, no consumer, no spread | **B** |
| Mycelium spread onto dirt (source light ≥9) | yes | no mycelium block | m |
| Grass death → dirt (light above ≤4 on random tick) | yes | no random-tick consumer | M |
| Farmland/path reversion → dirt | yes | blocks don't exist | m |
| Coarse/rooted dirt hoe → dirt (+hanging roots) | yes | blocks don't exist | m |
| Crafting 2 dirt + 2 gravel → 4 coarse dirt | yes | no crafting/items | m |
| Underground dirt blobs (7/chunk, size ≤160, Y0–160) | yes | subsoil only | m |
| Subsoil depth under grass | ~3 typical, varies | 2–4 plains/forest, 2 rocky — close | — |
| Plant support (sapling/cane/mushroom/berries/bamboo) | yes | no plant blocks yet; support rule unexpressed | m |
| Enderman holdable | yes | no enderman | m |
| Flammability (no), friction 0.6, map color 10, gravel sounds, harp | metadata | fields absent (Phase 0) | m |
| Redstone: opaque conductor, support for torch/wire/lever | yes | opaque cube ⇒ conducts; support pop-off only for wire today | m |

---

## 4. Parity plan (dependency order)

Dirt needs **no new state ids** and **no texture work**. Steps are ordered so
each lands independently; owners respect the crate dependency rules
(behavior/commands → registry+world; sim owns player interaction; additions
get their own engine or modify the single owner).

### Step 0 — Phase 0 schema fields dirt consumes (zc-registry)
Add to `BlockDef` (per `PHASE0-FOUNDATION.md`, dirt's row): `blast_resistance:
0.5`, `drops` (self), `flammability: (0,0)`, `friction: 0.6`,
`push_reaction: Normal`, `sound_group: Gravel`, `map_color: 10`,
`random_tick: false`, `gravity: false`, `support: None` (dirt needs no
support; it *provides* full-cube support — express via shape/occlusion as
today). Dirt id stays 2; no renumbering. Validator test asserts dirt row
equals §1.1 values.

### Step 1 — Sibling blocks (zc-registry, append-only ids; zc-meshing tiles)
Allocate in one append batch (next free ids after 123), each 1 state except
farmland (8 moisture states) and podzol/mycelium (2 snowy states — may defer
snowy until grass snowy lands; allocate both states now to avoid re-layout):
`coarse_dirt` 0.5/0.5, `rooted_dirt` 0.5/0.5, `podzol` 0.5/0.5,
`mycelium` 0.6/0.6, `farmland[moisture 0..7]` 0.6/0.6 filterLight 0,
15/16-high shape, `dirt_path` 0.65/0.65 filterLight 0, 15/16-high shape,
`mud` 0.5/0.5. Tiles: append to meshing tile table (atlas capacity 64 is the
constraint — 40 used, +~10 tiles for this family fits; the 1,286-block
program needs the atlas growth already named in Phase 0). Faithful textures:
copy from the official Faithful repos already cloned locally
(`~/workspace/faithful-ref/f{32,64}/…/block/`): `coarse_dirt.png`,
`rooted_dirt.png`, `podzol_top/side.png` (+snow side), `mycelium_top/side.png`,
`farmland.png` + `farmland_moist.png` (moisture 7 vs <7), `dirt_path_top/side.png`,
`mud.png`; register in both `pack.toml`s with the existing Faithful credit.
Dirt's own tile assignment is already done — verify only.

### Step 2 — Random-tick dispatch into behavior (zc-behavior owns rules; viewer/sim feeds positions)
`zc-sim` already samples MC-cadence random ticks (3/section). Wire the
composition root (viewer today, `zc-game` later) to pass sampled positions to
a new `BehaviorEngine::random_tick(world, registry, pos, rng)` entry.
Behavior depends on registry+world only; light is read from world nibbles
(`get_sky_light`/`get_block_light`, combined = max, with the caveat in §5.3).
Implement grass spread + grass death + mycelium spread exactly as §1.5
(4 attempts, offsets dx,dz∈[−1,1], dy∈[−3,1], source-above light ≥9, target
dirt only, cover not opaque and not water/lava/waterlogged). Determinism:
use behavior's seeded RNG stream, never hash order. This single step closes
the only **B**locker gap and is shared with the grass_block analysis — land
it once, there.

### Step 3 — Items, tools, use-on-block (new owner: item/inventory engine; sim consumes)
Dirt conversions are item actions, so they wait for: item registry (dirt
item, hoes, shovels, water bottle), held-item in sim input, a use-on-block
action distinct from place (right-click with tool ≠ place block), durability.
Then implement the transformer table as data (hoe: dirt/grass/path→farmland,
coarse→dirt, rooted→dirt+hanging roots; shovel: dirt-family→dirt_path;
bottle: dirt→mud), conditions: face ≠ down, air above (except rooted),
1 durability. Owner: a `zc-items` (or sim-internal module until it earns a
crate); behavior crate must not learn about items — conversions are plain
world edits reported like break/place edits so relight/remesh/replay see them.

### Step 4 — Mining time + drops (zc-sim + entities ItemDrop)
Timed breaking from hardness/tool speed (§1.2 table as test vectors);
on break, spawn drop per `drops` field (dirt → dirt item, any tool).
Requires ItemDrop entity (reserved/refused today in zc-entities) and pickup
into inventory from Step 3. Creative mode keeps instant break, no drop
(MC creative behavior).

### Step 5 — Reversion rules (zc-behavior, with farmland/path blocks from Step 1)
Dirt path → dirt on solid block placed above (neighbor-change hook, instant).
Farmland → dirt: trampling (entity landing event — needs sim/entities to
report fall-onto-block; farmland-side probability), solid above, dry+unplanted
random tick (Step 2 dispatch). Grass death already in Step 2.

### Step 6 — Worldgen blobs (zc-terrain)
Dirt ore blobs: 7 attempts/chunk, size 0–160, Y 0–160, replace
stone/granite/andesite/diorite (+tuff/deepslate when those exist). Must keep
terrain's pure-function determinism (seeded per chunk, no cross-chunk state
beyond the existing padded-slab pattern). Subsoil depth already close; leave.

### Step 7 — Metadata consumers (when their systems land)
Sound group Gravel → zc-audio; map color 10 → maps; friction 0.6 → physics
(default, no-op for dirt); push_reaction Normal → piston classification
replaces hardness heuristic; blast 0.5 → TNT resistance check replaces
hardness proxy. No dirt-specific code in any of these.

### Tests to add (exact assertions)
1. Registry: dirt def equals §1.1 (hardness 0.5, blast 0.5, opacity 15,
   emission 0, shovel, push Normal, gravity false, random_tick false);
   sibling ids append-only, dirt still id 2.
2. Spread: grass at (0,64,0), light 15 above, dirt at each of the 45 box
   cells → after forced random tick with seeded RNG, only dirt cells convert,
   coarse/rooted never; source-above light 8 → zero conversions; dirt with
   water above → no conversion; dirt with glass above → converts; dirt at
   dy=+2 or dy=−4 → never converts (range proof).
3. Grass death: grass with opaque block above, light above ≤4 → dirt after
   random tick; light above 5 → stays grass.
4. Transformer table (Step 3): hoe on dirt with air above → farmland
   moisture 0, durability −1; hoe with torch above → no change; hoe clicking
   bottom face → no change; shovel on dirt → dirt_path; shovel on coarse →
   dirt_path (not dirt); hoe on coarse → dirt; hoe on rooted → dirt +
   hanging-roots drop.
5. Mining (Step 4): hand break time 15 ticks (0.75 s), iron shovel 3 ticks
   (0.15 s), wrong-tool (pickaxe) still drops dirt.
6. Piston: dirt in push line moves, counts toward 12; sticky pull returns it.
7. TNT: dirt at blast edge destroyed per resistance 0.5 (regression vs proxy).
8. Terrain: dirt blob count per chunk within MC attempt budget; determinism
   hash unchanged for surface (blobs only replace stone-family underground).

**Size estimate:** dirt alone ≈ 0 (done). Family + spread + transformers:
Step 1 ~0.5 day, Step 2 ~1 day (shared with grass), Step 3 is the item-system
project (days, shared by all blocks), Steps 4–6 ~0.5 day each after Step 3.

---

## 5. Architecture blockers

1. **No item/tool/use system (blocker for §1.4, drops, mining time).**
   Sim input carries a hotbar *block id*; right-click means place. Hoe/
   shovel/bottle conversions, durability, drops and inventory have nowhere
   to live. This is not dirt-specific — it gates every tool interaction in
   the 1,286-block program. Recommendation: build `zc-items` as its own
   engine (item defs, stacks, tool tiers/speeds, transformer table as data)
   with sim depending on it; behavior stays item-agnostic and receives plain
   edits. Alternative (grow sim ad hoc) recreates the viewer-composition-root
   problem inside sim. Cost: the largest single piece; do it once, early.
2. **Random ticks sampled but not dispatched (blocker for spread/death).**
   The sampler and cadence already match MC; the missing piece is only the
   composition-root wiring + a behavior entry point. No redesign needed —
   but note behavior currently is purely scheduled-update driven; random
   tick is a second entry mode with its own RNG stream. Keep both
   deterministic and replay-recorded (edits flow through the same report
   path). Cost: small.
3. **Light semantics for spread rules (watch item, not blocker).**
   Behavior can read stored sky/block light from world, but MC's "light
   above" is the *effective* light including time-of-day sky darkening;
   our stored sky light is the noon value and day factor is a render/sim
   concept. Spread at night under open sky would wrongly pass the ≥9 check
   if only stored nibbles are read. Fix: pass effective-light context
   (day factor / sky-darken amount) into `random_tick`, or compute
   `max(block_light, sky_light − sky_darken)` at dispatch. Decide once;
   every light-gated random tick (crops, ice, snow) inherits it.
4. **Hardness heuristics standing in for real fields (minor, Phase 0).**
   Piston pushability and TNT destruction key off hardness ranges. Dirt
   happens to land correctly both ways, but the fields (`push_reaction`,
   `blast_resistance`) must land before blocks where the heuristic breaks
   (obsidian, bedrock-adjacent cases, immovable blocks). Already in Phase 0.
5. **Tile/atlas capacity (program-level).** Dirt family adds ~10 tiles;
   40/64 used. Fine now; atlas growth beyond 64 tiles is already a named
   Phase 0 task and must precede the wood/color waves.

No blocker is dirt-specific; dirt is a clean first consumer of Phase 0 +
random-tick dispatch + items.

---

## 6. Open questions for owner

1. **Item system timing**: dirt's hoe/shovel conversions wait for `zc-items`.
   Build items now (unlocks farming path: farmland → crops) or finish the
   basics wave as blocks-only first and accept dirt staying conversion-less?
2. **Spread speed**: exact MC cadence (randomTickSpeed 3) means a dirt patch
   greens over minutes. Keep exact, or expose a gamerule-style multiplier
   (MC itself has `randomTickSpeed` — parity includes the knob)?
3. **Dirt blobs in terrain**: adding underground blobs changes world hashes
   and cave look (dirt pockets in stone). Exact MC numbers, or skip blobs
   until granite/andesite/diorite exist to be replaced?
4. **Mud/bottle scope**: water-bottle→mud needs bottles/potions. Include mud
   block now (Step 1) with conversion later, or defer the whole mud branch?

---

*Status: analysis only — no code changed. Dirt numeric core and Faithful
textures already at parity; parity work is Steps 0–7 above, gated mainly on
Phase 0 schema, random-tick dispatch (shared with grass_block), and the
item/tool engine.*
