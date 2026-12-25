# Coarse Dirt — Deep Analysis & Parity Plan

Block: `minecraft:coarse_dirt` → proposed ZaCraftntion `zc:coarse_dirt`
(**no state id claimed here** — allocation comes from the programme ledger).
Sources: minecraft-data 26.1 `blocks.json` (structured values), Minecraft
Wiki `Coarse Dirt` / `Dirt` (behavior semantics), `docs/blocks/analysis/dirt.md`
(shared dirt-family rules), our code as cited. Target semantics: Java Edition.

**Verdict up front:** coarse dirt is dirt with exactly one defining difference —
grass blocks and mycelium **cannot spread onto it** — plus a hoe conversion
back to dirt and a crafting recipe. One state, full opaque cube, no gravity,
no random tick of its own. It does not exist in ZaCraftntion at all today
(zero `coarse` matches in registry/items/behavior/meshing/terrain/packs), but
every system it needs either exists (registry props, items/mining/loot,
grass-spread random tick, Faithful source textures) or is already gated on a
named shared system (tool use-on-block, crafting, dirt_path/mud blocks,
matching biomes). The spread immunity is free by construction **if** it gets
its own state id: `zc-behavior/src/grass.rs:86` converts only
`builtin::DIRT`. The main risks are bookkeeping (state/tile/item allocation
from one ledger) and not silently inheriting wrong registry defaults
(blast 0 / map color 0 / stone sound) instead of dirt's row.

---

## 1. Minecraft spec

### 1.1 Identity & properties

| Property | Value | Source |
|---|---|---|
| Block id (26.1 data) | 10; single state, protocol state id 11; item drops `[29]` | blocks.json |
| States / properties | **none** — exactly 1 state. No `snowy` variant | blocks.json `states: []` |
| Hardness | **0.5** (same as dirt) | blocks.json, Wiki |
| Blast resistance | **0.5** | blocks.json `resistance`, Wiki |
| Tool | shovel (`mineable/shovel`); **not required** — hand/any tool breaks it and it still drops | blocks.json, Wiki |
| Requires correct tool | **No** | blocks.json |
| Drops | **itself**, always, any tool or hand, incl. Silk Touch (same item) | blocks.json, Wiki |
| Transparent | No; full opaque cube | blocks.json |
| Light emission / filtering | 0 / **15** (fully blocks light) | blocks.json |
| Bounding / collision / selection box | full 1×1×1 cube (`boundingBox: "block"`) | blocks.json |
| Flammable | No; does not catch fire from lava | Wiki infobox |
| Gravity / falling | **No** — floats like dirt; only sand/gravel family falls | Wiki |
| Piston push reaction | Normal — pushable/pullable, counts toward the 12-block limit | Wiki piston rules (default) |
| Friction / speed / jump factor | 0.6 / 1.0 / 1.0 (defaults) | Wiki `Block` properties |
| Map color | **10 `DIRT`**, base RGB (151, 109, 77) — identical to dirt | Wiki infobox |
| Note-block instrument | default (harp) | Wiki infobox |
| Sound group | `gravel` sound type, same values as dirt: break/place vol 1.0 pitch 0.8, hit vol 0.25 pitch 0.5, fall vol 0.5 pitch 0.75, step vol 0.15 pitch 1.0, attenuation 16 | Wiki Coarse Dirt §Sounds (JE) |
| Stack size (item) | 64 | blocks.json |
| Renewable | Yes — crafting loop (below) also converts gravel into dirt | Wiki |

### 1.2 Breaking times (Java, seconds, no enchantments/effects)

Identical to dirt (hardness 0.5, shovel class, no tier requirement):
hand 0.75, wood shovel 0.4, stone 0.2, copper 0.15, iron 0.15,
diamond 0.1, netherite 0.1, gold 0.1. In 20 TPS ticks via
`ceil(hardness × 30 / speed)`: hand 15, wooden shovel 8. Wrong tool costs
time only, never the drop.

### 1.3 The defining rule: spread immunity

- **Grass blocks cannot spread onto coarse dirt**, and **mycelium cannot
  spread onto coarse dirt** (Wiki: "a variant of dirt which grass blocks and
  myceliums cannot spread to"). This is the block's entire purpose: a
  dirt-colored surface that stays dirt-colored next to grass/mycelium, in any
  light, forever. Rooted dirt shares the property.
- Mechanism: grass/mycelium spread targets are exactly `minecraft:dirt`
  (see dirt.md §1.5 for the 4-attempt 3×5×3 box, source light ≥ 9, cover
  rules). Coarse dirt is simply not in the target set — there is no
  coarse-dirt-side ticking, decay, or light check. It never converts on its
  own, under any cover or darkness.
- Corollary: coarse dirt placed where grass would spread is a permanent
  barrier cell; grass can still spread *around/over* it to dirt beyond,
  within the 3×5×3 attempt box.

### 1.4 Conversions (item use on coarse dirt)

Common transformer conditions (dirt.md §1.4): clicked face must not be
`down`; **air directly above** (`#air` tag — torch/snow layer above blocks
it); tool loses 1 durability.

1. **Hoe → dirt** (not farmland — two hoe passes total to farm: coarse →
   dirt → farmland). Sound `item.hoe.till`. This makes the crafting recipe
   a gravel→dirt conversion loop.
2. **Shovel → dirt path** (15/16 high, hardness/blast 0.65, filterLight 0),
   sound `item.shovel.flatten`. Coarse dirt is in `#turns_into_dirt_path`.
3. **Water bottle / splash / lingering water bottle → mud** (hardness/blast
   0.5, full cube); splash/lingering converts coarse dirt in the splash area.
4. No other conversions: it is not in `#turns_into_farmland`, bone meal does
   nothing to it directly, and nothing converts *into* coarse dirt except
   crafting and worldgen.

### 1.5 Crafting

**2 dirt + 2 gravel in a 2×2 checkerboard → 4 coarse dirt** (shaped recipe,
dirt and gravel on opposite diagonals; fits a 2×2 grid, so inventory
crafting suffices — no table required). Net-neutral in block count
(4 ingredients → 4 blocks), but combined with hoe-tilling it converts
gravel into dirt 1:1 at the cost of hoe durability.
*Uncertainty:* whether the mirrored diagonal is accepted as a distinct
pattern or via shaped-recipe horizontal mirroring — verify against the
recipe JSON when the crafting engine lands; both diagonals must work in
practice.

### 1.6 Generation (where coarse dirt comes from in worldgen)

- **Surface patches** (large patches replacing the grass surface layer) in:
  windswept savanna, wooded badlands, old growth pine taiga, old growth
  spruce taiga — and, per current Wiki, dappled forest.
  *Uncertainty:* the biome list is version-sensitive (dappled forest is a
  recent biome; older lists name "savanna" more broadly and giant-tree
  taiga variants). Exact patch size/density/noise parameters are **not**
  pinned here — they belong to the biome/surface-rule work and must be
  taken from the data generator / configured-feature definitions for the
  target version, not guessed.
- **Structures:** mushroom farm rooms in woodland mansions; trail ruins
  (buried in dirt/gravel/coarse dirt). Amounts per structure not pinned here.
- It does **not** generate as underground ore blobs (unlike dirt), and is not
  a subsoil layer under grass in ordinary biomes.

### 1.7 Entity / support / redstone interactions

- Full solid cube: supports torches, buttons, snow layers, plants. Saplings,
  sugar cane (adjacent-water rules), mushrooms (light rules), bamboo,
  flowers, and sweet berries can be planted on coarse dirt directly —
  same plant-support set as dirt.
- Mob spawning: valid spawn floor like dirt (light rules decide); passive
  animal spawning requires grass block, so coarse patches do not spawn
  passives.
- **Enderman-holdable**: believed to be in the `enderman_holdable` tag like
  dirt. *Uncertainty:* not verified against the tag data in this pass —
  confirm from the data generator before an enderman implementation relies
  on it.
- Redstone: normal opaque solid — conducts strong/weak power like dirt/stone,
  can be powered, wire/torch/lever can sit on it. No emission, no reaction.
- Snow: a snow *layer* can rest on it; no snowy variant, snowfall never
  converts it.

---

## 2. ZaCraftntion today

| Aspect | State | Where |
|---|---|---|
| Registry def | **absent** — no `zc:coarse_dirt` row, no constant; `BUILTIN_COUNT = 125` (ids 0..=124, last = snowy grass) | `crates/zc-registry/src/builtin.rs:11,23` |
| Props template | dirt's row exists to copy: blast 0.5, map_color 10, `SoundGroup::Gravel`; **warning:** `apply_minecraft_props` defaults are blast 0.0 / map_color 0 / `SoundGroup::Stone` with `drop = Some(key)`, `sight_opaque`/`spawn_surface` derived from opacity/shape — a bare new row would silently get wrong blast/map/sound | `crates/zc-registry/src/builtin.rs:701-740`; defaults `crates/zc-registry/src/lib.rs:260-280` |
| Items | **absent** — no coarse-dirt block item in `ITEMS` (dirt/gravel items exist, append-only ids); hoes/shovels of all tiers exist as tool items with speed/tier/durability | `crates/zc-items/src/lib.rs:101-206` |
| Mining/loot | generic engine ready: `break_ticks` (hardness×30/speed harvestable), `can_harvest` (no tier gate when `requires_correct_tool=false`), `resolve_loot` falls through to `props.drop` item key — coarse dirt needs **zero loot code** once def + item exist | `crates/zc-items/src/lib.rs` (`break_ticks`/`can_harvest`/`resolve_loot`) |
| Grass spread | implemented and wired (random tick, 4 attempts, 3×5×3, brightness rules, sky darkening); target check is exactly `world.get_block(target) == builtin::DIRT` — **spread immunity is automatic** for any distinct coarse-dirt id, no behavior change needed | `crates/zc-behavior/src/grass.rs:1-96` (target check :86) |
| Mycelium | block does not exist, so mycelium-spread immunity is currently vacuous; when mycelium lands its spread must use the same dirt-only target rule | registry (absent) |
| Tool use-on-block | **does not exist** — sim right-click is place-block or lever toggle; held item identity is not threaded into interaction, so hoe→dirt / shovel→path / bottle→mud cannot be expressed. Dirt_path and mud blocks also absent | `crates/zc-sim/src/interaction.rs:62-130` |
| Crafting | **does not exist** — no recipe engine/crate; the 2+2→4 recipe has nowhere to live yet | workspace crates |
| Meshing/texture | no tile allocated (`BUILTIN_TILE_COUNT = 42`, tiles 0..=41, atlas capacity 64 / u64 tint mask); Faithful source `coarse_dirt.png` **exists in both local clones** (`~/workspace/faithful-ref/f32|f64/assets/minecraft/textures/block/coarse_dirt.png`) but is not bundled in either pack (no file in `tiles/`, no `pack.toml` entry) | `crates/zc-meshing/src/tiles.rs:8-84`; `crates/zc-render/assets/packs/faithful-{32x,64x}/` |
| Terrain | **no generation** — biomes are only Ocean/Plains/Forest/Desert/RockyHills (none of the coarse-dirt biomes exist); surface rules emit grass/sand/gravel/stone only; no structures | `crates/zc-terrain/src/config.rs:10-21`, `lib.rs:841-883` |
| Behavior (other) | nothing to add: no gravity (correct by absence from gravity flag), no random tick, piston/TNT read `push`/`blast_resistance` props once the row is filled | `crates/zc-registry/src/lib.rs:225-258` (BlockProps) |

---

## 3. Gap table

Severity: **B**locker = visibly wrong in normal play; **M**ajor = missing
interaction players will try; **m**inor = numeric/metadata parity;
**—** = already correct / free by construction.

| Property / behavior | Minecraft | Ours | Sev |
|---|---|---|:---:|
| Block exists (1 state, full opaque cube, 0.5/0.5, shovel, opacity 15) | yes | absent entirely | **B** |
| Faithful texture 32+64, all faces | `coarse_dirt.png` | source in local Faithful clones, not bundled/mapped | **B** |
| Grass cannot spread onto it | immune | automatic once distinct id exists (`grass.rs:86` dirt-only) — needs regression test, no code | — |
| Mycelium cannot spread onto it | immune | no mycelium block yet; rule must be dirt-only when it lands | m |
| Drops itself, any tool/hand | yes | loot engine ready; needs def `drop` + item row only | M |
| Breaking times (0.75 hand / 0.4 wood shovel …) | timed | `break_ticks` generic; correct once hardness/tool set | — |
| Hoe → dirt (air above, face ≠ down, 1 durability) | yes | hoes exist; no use-on-block action in sim | M |
| Shovel → dirt path | yes | no dirt_path block, no use-on-block | M |
| Water bottle → mud | yes | no mud, no bottles | m |
| Crafting 2 dirt + 2 gravel → 4 | yes | dirt/gravel items exist; no crafting engine | M |
| Surface-patch generation (savanna/badlands/taiga…) | yes | none of those biomes exist; surface rules have no coarse dirt | M |
| Structure generation (mansion mushroom rooms, trail ruins) | yes | no structures | m |
| Plant support (sapling/cane/mushroom/bamboo/flowers/berries) | yes | no plant blocks yet; support rule unexpressed | m |
| Map color 10 / gravel sounds / harp / friction 0.6 / push Normal | metadata | fields exist; row must set blast/map/sound explicitly or defaults lie | m |
| Piston push/pull counts to 12; TNT blast 0.5 | normal / 0.5 | correct once props row filled (engines read props) | — |
| Enderman-holdable | believed yes (unverified) | no enderman | m |
| Redstone conductor/support; snow layer rests; spawn floor | yes | follows from full opaque cube + derived props | — |

---

## 4. Parity plan (dependency order)

Allocation needs (claim **no** ids here; one ledger assigns): **1 block
state**, **1 meshing tile**, **1 item**, **1 crafting recipe**, 2 texture
files (32x + 64x packs). No random-tick, gravity, or behavior code.

### Step 1 — Registry row (zc-registry)
Append `zc:coarse_dirt` as an opaque cube, hardness 0.5, `ToolTag::Shovel`,
and an explicit props arm mirroring dirt: `blast_resistance = 0.5`,
`map_color = 10`, `sound = SoundGroup::Gravel`; leave `random_tick=false`,
`gravity=false`, `push=Normal`, `friction=0.6`, `requires_correct_tool=false`,
`drop = Some("zc:coarse_dirt")` (the default `Some(key)` already yields this,
but assert it in tests rather than trusting the default). Update
`BUILTIN_COUNT` and the count-sensitive tests (registry len, UI inventory
count) in the same change. Append-only: no existing id changes meaning.

### Step 2 — Tile + Faithful texture (zc-meshing, zc-render packs)
Allocate one tile id from the ledger (42/64 used — fits; atlas growth is a
programme-level task, not this block's). `tile_for_face` returns it for all
six faces; no tint. Copy `coarse_dirt.png` from the official Faithful clones
into both packs' `tiles/`, register in both `pack.toml`s, keep the existing
`CREDITS.md`/`LICENSE.txt` attribution untouched (only-needed-tiles rule:
exactly one tile). Verify 32×32 and 64×64 dimensions and that the loader's
downsample path is not exercised.

### Step 3 — Item (zc-items)
Append `block_item("zc:coarse_dirt", <allocated state>)`, stack 64, no fuel.
Mining/loot then work with zero new code: hand break 15 ticks, wooden
shovel 8 ticks, self-drop with any tool. Creative inventory/hotbar pick it
up via the registry-driven UI; survival place-consume is generic.

### Step 4 — Spread-immunity regression tests (zc-behavior tests only)
No production change. Tests (§5) prove grass never converts coarse dirt
while converting adjacent dirt in the same setup — this locks the defining
rule against a future "dirt-family tag" refactor silently breaking it. When
mycelium is implemented, its spread reuses the dirt-only target predicate;
add the coarse-dirt case to its tests then.

### Step 5 — Tool use-on-block (shared system; sim + items)
Gated on the placement/use context work already named in the programme
(clicked face + hit position + held item threaded through sim interaction,
use-beats-place). Then coarse dirt is one row in the transformer table:
hoe → `zc:dirt`, shovel → `zc:dirt_path` (block must exist), conditions
face ≠ down + air above + 1 durability. Owner: transformer table as data in
zc-items (or the use-action owner), sim executes the edit through the normal
edit report path (relight/remesh/replay); zc-behavior stays item-agnostic.
Water-bottle → mud waits for bottles/mud; do not stub it.

### Step 6 — Crafting recipe (shared crafting engine)
Gated on the crafting system (recipes + tag ingredients). One shaped 2×2
recipe: dirt/gravel checkerboard → 4× coarse dirt. Verify mirrored-diagonal
acceptance against the recipe JSON (§1.5 uncertainty) and encode whichever
form matches. No coarse-specific code beyond the recipe row.

### Step 7 — Worldgen (zc-terrain, with biome work)
Gated on savanna/wooded-badlands/old-growth-taiga biomes existing. Surface
rule: coarse-dirt patches replace the grass surface layer per the target
version's configured features (parameters to be sourced, §1.6 uncertainty —
not invented). Determinism: pure function of seed/coords like existing
surface rules; expect world-hash changes only in affected biomes. Structure
placement (mansion/trail ruins) belongs to the structures engine, later.

### Tests to add (exact assertions)
1. Registry: def equals §1.1 (hardness 0.5, blast 0.5, opacity 15, emission
   0, shovel, push Normal, gravity/random_tick false, map_color 10, sound
   Gravel, drop `zc:coarse_dirt`); id is the ledger-allocated append, dirt
   still id 2, `BUILTIN_COUNT` consistent.
2. Items/mining: `break_ticks` hand = 15, wooden shovel = 8, wooden pickaxe
   (wrong tool) = 15 with drop still resolved; `resolve_loot` any held item
   → exactly `[(coarse_dirt, 1)]`.
3. Spread immunity: grass source, brightness ≥ 9 above, coarse dirt and
   dirt both inside the 3×5×3 box with survivable cover — after forced
   random ticks covering all attempt offsets, dirt converts, coarse dirt
   never does; coarse dirt under opaque cover/darkness also never changes
   (no decay path).
4. Meshing: all six faces resolve to the allocated tile; tile count and
   pack manifests agree in both packs.
5. Transformer (Step 5, when it lands): hoe on coarse dirt, air above,
   side/top face → dirt, durability −1; hoe with torch above → no change;
   hoe on bottom face → no change; shovel → dirt_path; hoe on the resulting
   dirt → farmland (two-pass proof).
6. Crafting (Step 6): both checkerboard diagonals → 4 coarse dirt;
   3+1 arrangements → no match.
7. Terrain (Step 7): coarse dirt appears only as surface patches in the
   designated biomes, never as subsoil/blob; determinism hash stable across
   runs for a fixed seed.

**Size estimate:** Steps 1–4 are a small single change (row + tile + item +
tests; textures are copies). Steps 5–7 are shared-system gated and cost
coarse dirt one table row each.

---

## 5. Architecture blockers

1. **No tool use-on-block / placement context (blocks hoe/shovel rules).**
   Sim interaction knows a hotbar block id and a raycast hit; it does not
   know the held *item*, and right-click means place (lever toggle aside).
   This is the same blocker named for oak_log stripping and dirt
   tilling/pathing — one shared fix (held-item kind + clicked face/hit
   position in sim, use-beats-place, transformer table as data), bought
   once for the whole dirt/wood family. Coarse dirt adds no new requirement
   beyond a table row.
2. **No crafting engine (blocks the recipe).** Recipes, grid matching, and
   tag ingredients are programme-level work (oak_planks analysis). Coarse
   dirt's recipe is the simplest shaped case (2×2, no tags) and is a good
   early test vector for that engine, but must not be special-cased.
3. **Biome set does not include any coarse-dirt biome (blocks generation).**
   Terrain has 5 biomes; savanna/badlands/taiga variants, their surface
   rules, and patch features are biome-programme work. Adding coarse-dirt
   patches to Plains/Forest as a placeholder would be *wrong* parity —
   explicitly do not.
4. **Allocation ledger discipline (process, not code).** State id, tile id,
   and item id must come from the single programme ledger in one change
   (count-sensitive tests in registry/UI/meshing will catch a partial
   allocation). Atlas headroom is fine for this block (42/64) but the
   64-tile/u64-mask cap remains the programme constraint behind it.
5. **Registry default trap (minor).** `apply_minecraft_props` defaults
   (blast 0, map 0, stone sound) are wrong for this block; the explicit
   props arm in Step 1 plus the exact-assertion test are the guard. Same
   trap awaits every future dirt-family row (podzol, rooted dirt, mud).

No blocker is coarse-dirt-specific; it is a clean, small consumer of
existing systems plus three already-named shared systems.

---

## 6. Open questions for owner

1. **Generation timing:** land Steps 1–4 now (block obtainable via creative
   inventory / commands, spread-immunity usable in builds) and defer
   natural generation until savanna/badlands/taiga biomes exist — or hold
   the block until it can generate naturally? (Recommendation: land now;
   crafting later makes it survival-obtainable before biomes arrive.)
2. **Crafting order:** coarse dirt's 2×2 recipe is a minimal shaped-recipe
   test case. Should it be in the crafting engine's first recipe batch
   (with planks/sticks/tools), given it also unlocks the gravel→dirt loop?
3. **Target version for biome list:** pin generation to 26.1 data (current
   BLOCK-LIST source) or wait for the 26.3 data pull, given the
   dappled-forest uncertainty in §1.6?

---

*Status: analysis only — no code changed, no ids claimed. Coarse dirt is
absent today; Steps 1–4 (registry row, tile + Faithful texture, item,
immunity tests) need no new architecture. Hoe/shovel conversions, crafting,
and natural generation wait on the shared use-on-block, crafting, and biome
systems respectively.*
