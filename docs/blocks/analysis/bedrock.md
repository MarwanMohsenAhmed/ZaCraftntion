# bedrock — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Bedrock" and
"Material rule" (accessed 2026-12-25), and the current ZaCraftntion code
cited inline.

## 0. Verdict in one paragraph

Bedrock is the closest-to-parity block studied so far: state 6 already
exists with hardness -1, blast resistance 3,600,000, `PushReaction::Block`,
no drop, Faithful tile 7 in both packs, survival mining refused, TNT
survival tested, piston immovability tested, and — the pleasant surprise —
the overworld floor gradient in `zc-terrain` already matches Minecraft's
exact per-layer probabilities (100/80/60/40/20% at y=-64..-60). The real
gaps are small but sharp: map colour is 0 instead of 11 STONE,
`spawn_surface` is true by shape-default while Minecraft mobs never spawn
on bedrock, creative-mode breaking is refused where Minecraft creative
breaks bedrock instantly, there is no bedrock **item** row (so `/give`
and pick-block cannot work; only the state-list creative inventory can
place it), and below the floor our physics installs an invisible solid
cube at y<-64 where Minecraft has void damage. Everything else —
Nether roof, End structures, wither/dragon immunity tags, beacon
transparency, end-crystal placement — is consumer systems that do not
exist yet; the row must not pretend otherwise. Allocation: **0 new
states, 0 tiles, 1 appended item id**.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:bedrock`, block + item, stack 64 | Wiki, data |
| Block states | 1 (no properties; JE) | data (`states: []`, min=max state id) |
| Hardness | -1 (infinite; breaking time ∞ in Survival) | data + Wiki |
| Blast resistance | 3,600,000 | data (`resistance`) + Wiki |
| Luminous | no (emission 0) | data |
| Light filtering | `filterLight = 15`, fully opaque | data |
| Collision / shape | full cube (`boundingBox: block`) | data |
| Tool | none; no tool speeds or enables breaking | Wiki |
| Drops | nothing, ever (`drops: []`; no loot table) | data + Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Map color | **11 STONE** | Wiki |
| Note-block instrument | Bass Drum | Wiki |
| Sound type | `stone` (break/place/step/hit/fall) | Wiki |
| Push reaction | BLOCK: pistons and sticky pistons cannot move it; it also cannot be pulled, and breaks slime/honey structure movement by being immovable | Wiki |
| Friction | default 0.6 | (no special value) |
| Redstone | opaque conductor: carries strong/weak power like stone, supports wire/torch/lever/rail placement on top | general opaque-cube rules |
| Suffocation | yes (opaque full cube) | general rules |
| Mob spawning | **mobs do not spawn on bedrock** (`isValidSpawn` false despite full-cube top) | Wiki |
| Enderman | cannot place a held block onto bedrock | Wiki |
| Beacon | treated as **transparent**: beams pass through (enables Nether beacons under the roof) | Wiki |
| End crystal | one of only two blocks an end crystal can be placed on (other: obsidian); placing one on bedrock in the End sets it on fire | Wiki |
| Fire | in the End, fire on bedrock never extinguishes naturally (tag `infiniburn_end`), does not spread | Wiki |
| Tags (JE) | `dragon_immune`, `wither_immune`, `features_cannot_replace`, `geode_invalid_blocks`, `blocks_wind_charge_explosions`, `infiniburn_end` | Wiki data values |
| Renewable | "Yes" in infobox only via End exit-portal regeneration; not obtainable in Survival | Wiki |

### 1.2 Obtaining and breaking

- Obtainable **only** from the Creative inventory, pick-block in
  Creative, or commands (`/give`, `/setblock`, `/fill`). No recipe, no
  loot, no survival source; glitch-obtained bedrock item in Survival is
  placeable like any block item and then permanent.
- Survival/Adventure: cannot be broken by any tool, enchantment, or
  haste level. Hardness -1 is not "very slow", it is a hard refusal.
- **Creative: breaks instantly** like any block, drops nothing. This is
  the one breaking path that exists and it is easy to get wrong by
  treating -1 as universally unbreakable.
- Commands can replace/remove it (`/setblock`, `/fill`, structure
  placement); removed exit-portal bedrock regenerates on dragon
  defeat/re-summon.
- Explosions never destroy it: TNT, creeper, bed/respawn-anchor,
  end crystal, wither spawn blast and blue skulls all fail against
  3,600,000 resistance. This is numeric (blast model), not a special
  case — but see 1.4 for the non-explosion destroyers where numbers
  alone are not enough.

### 1.3 Natural generation

Overworld floor (JE material rule `vertical_gradient`,
`random_name: minecraft:bedrock_floor`, true at/below y=-64, false
at/above y=-59; success probability `(false_at_and_above - Y) /
(false_at_and_above - true_at_and_below)`):

| y | P(bedrock) | otherwise |
|---|---|---|
| -64 | 1.0 (solid plane) | — |
| -63 | 0.8 | deepslate |
| -62 | 0.6 | deepslate |
| -61 | 0.4 | deepslate |
| -60 | 0.2 | deepslate |
| -59 | 0 | deepslate (gradient ends) |

The draw is a per-position positional random seeded by world seed, so
the pattern is seed-dependent but position-deterministic (chunk order
does not matter). Caves, ravines, ores, geodes and features never
replace it (`features_cannot_replace`, `geode_invalid_blocks`); cave
carving stops above the band in practice because the floor rule runs
as a material rule on solid terrain, and carvers do not cut bedrock.

Nether: floor gradient y=0 (solid) fading to y=5 (P = 1.0/0.8/0.6/0.4/
0.2 at y=0..4, netherrack in gaps); **roof** mirrored: y=127 solid,
P = 0.8/0.6/0.4/0.2 at y=126/125/124/123, nothing at y=122. The roof
seals the dimension; above it (y>=128) is buildable empty space in JE
reachable only by glitch/creative, and mobs do not spawn on the roof
bedrock (same spawn rule).

End: no floor (void below the islands is real). Bedrock appears only
as structure: one block atop each End spike under its crystal, the
exit-portal podium, and 12 blocks per End gateway.

Below y=-64 (Overworld/Nether) and below the End islands is the void:
players in Survival/Adventure take void damage (4 HP per half-second
class, unpreventable by armour) and non-player entities die/despawn.
There is no invisible floor.

### 1.4 Wither / ender dragon exceptions (immunity, not vulnerability)

Neither boss breaks bedrock; both have explicit immunity lists that
matter because their block destruction is **not** purely blast-based:

- **Wither**: body-block-breaking (when damaged / moving through
  blocks) and blue-skull explosions destroy almost everything
  including obsidian, but blocks in `wither_immune` (bedrock, end
  portal/frame, end gateway, command blocks, barrier, structure
  blocks, jigsaw, moving piston, end portal...) survive. Hence
  bedrock cages / wither traps under the exit portal. A blast-only
  model would wrongly let the wither eat obsidian-class blocks at
  bedrock's resistance or wrongly spare them; immunity must be data.
- **Ender dragon**: destroys blocks it flies through except
  `dragon_immune` (bedrock, obsidian, end stone, iron bars, end
  gateway/portal, command blocks, barrier...). Note obsidian is
  dragon-immune but not wither-immune — the two sets differ, so one
  shared "boss-proof" flag would be wrong.
- Wind-charge explosions are blocked by `blocks_wind_charge_explosions`
  (bedrock included) — a third, smaller consumer of the same idea.

### 1.5 Rendering

Single tile all faces, no tint, opaque pass, full-cube culling.
Faithful `bedrock.png` exists in both sparse refs (f32/f64) and is
already bundled. No emissive, no animation, no biome variant.

## 2. ZaCraftntion today

- **Registry** (`crates/zc-registry/src/builtin.rs:205,564,999`):
  `BEDROCK = BlockStateId(6)`, `opaque_cube("zc:bedrock", -1.0,
  ToolTag::None)`; props arm sets `blast_resistance = 3_600_000.0`,
  `push = PushReaction::Block`, `drop = None`. Correct. But the arm
  does **not** set `map_color` (stays default 0, Minecraft 11) and
  relies on defaults for `sound = Stone` (correct value, implicit)
  and `spawn_surface`, which `apply_minecraft_props` derives as
  `has_collision && FullCube` = **true** (Minecraft: false).
  `sight_opaque` true, friction 0.6, ignite/burn 0: correct.
  Registry test asserts `!bedrock.is_breakable()`
  (`crates/zc-registry/src/lib.rs:1139`).
- **Survival mining** (`crates/zc-items/src/lib.rs:369`):
  `break_ticks` returns `None` for hardness < 0; test asserts bedrock
  `None` (`crates/zc-items/tests/items_tests.rs:33`). Viewer mining
  gates on `def.is_breakable()`. Correct and complete.
- **Creative breaking** (`crates/zc-sim/src/interaction.rs:38`): the
  module is documented "Creative instant block break", yet `try_break`
  refuses any `!def.is_breakable()` with `ActionRefusal::Unbreakable`,
  and `sim_tests.rs:622` (`break_stone_bedrock_refused...`) locks that
  in. **Deviation**: Minecraft creative breaks bedrock instantly.
- **Explosion** (`crates/zc-behavior/src/tnt.rs:91`):
  `is_blast_destructible` = blast < 100 threshold; bedrock survives;
  test places bedrock inside radius 4 and asserts survival
  (`tnt_piston_tests.rs:173,252`). Correct outcome, heuristic model
  (no falloff yet — bedrock must stay immune under any future power).
- **Piston** (`crates/zc-behavior/src/piston.rs:68-105`): classification
  reads `props.push`; `Block` -> `Immovable`; test asserts bedrock
  blocks extension (`tnt_piston_tests.rs:528`). Sticky-pull against
  bedrock is not separately asserted.
- **Terrain** (`crates/zc-terrain/src/lib.rs:538,558,897`): y=MIN_Y
  (-64) always bedrock; band y<=-60 with `is_bedrock_rough`
  probabilities 0.80/0.60/0.40/0.20 at -63/-62/-61/-60, per-cell
  seeded hash (`SALT_BEDROCK`) — **exactly the Minecraft gradient**.
  Gaps in the band are stone (no deepslate block exists yet), not
  deepslate. `CAVE_MIN_Y = -55` (`features.rs:16`) means caves never
  carve the band — bedrock-safe, at the price of no caves at
  -59..-56 either. Tests assert only the -64 plane and that caves do
  not carve it (`terrain_tests.rs:174,398`); no distribution test, no
  "no bedrock above -60" assertion.
- **Items** (`crates/zc-items/src/lib.rs:102-130`): **no bedrock item
  row**. The creative inventory lists registry states, so bedrock is
  findable/placeable there (UI test searches "bedrock", 1 match,
  `roast_r10_tests.rs:447`), but it cannot exist in a Survival
  inventory, `/give bedrock` has no item to resolve, and pick-block
  does not exist anywhere. `resolve_loot` would return empty
  (`drop = None`) even if a break path called it.
- **Spawn** (`crates/zc-entities/src/store.rs:987`): natural spawn
  checks `has_collision && props.spawn_surface`; bedrock passes both,
  so mobs **can** spawn standing on bedrock (e.g. an exposed floor
  patch or a creative-placed platform). Minecraft: never.
- **World bounds / void** (`crates/zc-world/src/lib.rs:56-58`,
  `crates/zc-physics/src/shapes.rs:61`): world Y is -64..=191
  (Minecraft Overworld -64..319). Physics treats `y < MIN_Y` as a
  solid unit cube ("world floor") and raycast terminates there: if
  commands remove the -64 bedrock, the player stands on an invisible
  floor instead of falling into void damage. No void damage exists.
- **Dimensions**: none. No Nether floor/roof, no End structures, no
  wither/dragon/enderman/beacon/end-crystal/fire consumers. Commands
  `setblock`/`fill` can replace bedrock (correct, matches MC);
  `give` cannot produce it (above).

## 3. Gap table

| # | Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| G1 | Map colour | 11 STONE | 0 (unset) | small, data |
| G2 | Mob spawn on top | never | allowed (`spawn_surface` shape-default) | gameplay-visible |
| G3 | Creative break | instant, no drop | refused `Unbreakable`, test-locked | gameplay-visible |
| G4 | Item form | stack 64, creative/pick-block/commands only | no item row; state-list placement only, `/give` fails | medium |
| G5 | Band gaps | deepslate | stone (deepslate block absent) | visual, other block's wave |
| G6 | Generation tests | gradient 100/80/60/40/20, none above -60 | code matches, tests assert only -64 plane | regression risk |
| G7 | Void below floor | void damage/death, no floor | invisible solid cube y<-64, no void damage | medium, owner call |
| G8 | Nether floor+roof, End structures | gradients y0-4 / 123-127; spike/podium/gateway bedrock | no dimensions | deferred system |
| G9 | Wither/dragon immunity | distinct `wither_immune` / `dragon_immune` sets | no bosses, no tag schema | deferred system |
| G10 | Beacon transparency, enderman no-place, end-crystal support, infiniburn_end | special-case consumers | consumers absent | deferred system |
| G11 | Sticky-piston pull | immovable | code path same `Immovable`, unasserted | test only |
| G12 | World height | Overworld to 319, Nether roof 127 in 256 grid | single world -64..191 | architecture, deferred |

Non-gaps checked: hardness/blast/push/drop/sound/friction/flammability/
opacity/suffocation/redstone conduction/support-for-placement (opaque
cube defaults all correct); survival mining refusal; TNT survival;
piston extension block; overworld gradient probabilities and per-cell
seeded determinism; Faithful tile both packs; command replace.

## 4. Parity plan

Allocation: **0 states** (state 6 stands), **0 tiles** (tile 7 stands),
**1 item id** appended in `zc-items` (append-only, never renumber).

### Step 1 — registry row completion (`zc-registry`)

In the `"zc:bedrock"` arm of `apply_minecraft_props`: `map_color = 11`,
`sound = SoundGroup::Stone` (explicit, not default-by-accident),
`spawn_surface = false`. Nothing else changes. This fixes G1+G2 at the
data layer; `zc-entities` already consumes `spawn_surface`, no entity
code change. Regression test: bedrock props exact-asserted
(hardness -1, blast 3.6M, push Block, drop None, map 11, spawn false).

### Step 2 — item row (`zc-items`)

Append `block_item("zc:bedrock", builtin::BEDROCK)` (stack 64, no
fuel). No recipe, no loot entry — survival-unobtainable by
construction, exactly as Minecraft. Verify: `/give` resolution path
(commands -> item key) now finds it; `resolve_loot(bedrock)` still
empty; creative inventory does not double-list (state list vs item —
check `zc-ui` filter; if it lists states, bedrock appears once as
today). Pick-block remains a viewer feature for later; the item row
is its prerequisite.

### Step 3 — gamemode-aware breaking (`zc-sim`, viewer)

`try_break` must know the mode: Creative bypasses the hardness<0
refusal (instant break, no drop — creative already drops nothing);
Survival keeps `Unbreakable`. Do **not** simply delete the check:
today `zc-sim` interaction is creative-only and the viewer does
Survival mining separately, but the refusal is the only survival
guard if sim ever owns survival breaking, so thread an explicit
`BreakMode`/gamemode parameter through `Sim::step` input rather than
inferring. Update `break_stone_bedrock_refused...` into two exact
tests: creative breaks bedrock to air with a `BlockEdit`; survival
refuses and the block stands. Viewer F4 path already gates on
`is_breakable()` — assert it stays refused there.

### Step 4 — generation distribution tests (`zc-terrain`, tests only)

No code change (gradient already exact). Add: over a multi-chunk
region, per-layer bedrock fraction at -63/-62/-61/-60 within
tolerance of 0.8/0.6/0.4/0.2 (binomial bounds, fixed seed so the test
is deterministic, tolerance wide enough to not be a hash snapshot);
zero bedrock above -60; -64 plane complete (exists). When deepslate
lands, band gaps become deepslate in the same terrain branch — note
it in that wave, do not fake it now (G5). Cave floor: lowering
`CAVE_MIN_Y` toward -59 is a terrain-feel decision (caves currently
stop at -55), not a bedrock requirement; bedrock safety must then
come from carver replace-set excluding bedrock, asserted by test.

### Step 5 — piston/explosion exact tests (`zc-behavior`, tests only)

Sticky piston retract with bedrock in the pull cell: bedrock stays,
no edit. Explosion adjacency: bedrock at distance 1 from primed TNT
survives and does not shield-or-amplify beyond current model (assert
current behaviour; when blast falloff lands, bedrock immunity at
maximum power becomes the invariant to keep). Falling block landing
on bedrock: lands as block (support = full cube) — assert once, it
is the floor every falling sand/gravel column ends on.

### Step 6 — void decision (owner, then `zc-physics`/`zc-sim`)

Either keep the invisible y<-64 safety floor as a documented
deviation, or implement Minecraft void: remove solid-below-MIN_Y,
player below y=-64 takes void damage on a timer, entities below die/
despawn, raycast already terminates. This is a feel/safety call, not
a bedrock-row fix; bedrock's job is only to make the void unreachable
in normal play. Recommend implementing void when dimensions or
command-removed floors become real gameplay; until then document.

### Deferred with their systems (do not stub)

- Dimensions (`zc-terrain` per-dimension config + world height):
  Nether floor gradient y0..4, roof gradient y123..127 (mirror
  probabilities 0.2/0.4/0.6/0.8 upward), End spike/podium/gateway
  placement. Needs dimension architecture first (G8/G12).
- Boss immunity tags: when wither/dragon land, add tag data to
  registry props (two distinct sets, 1.4) consumed by their
  block-destruction code; never derive from hardness/blast (obsidian
  splits the sets). Wind-charge tag likewise with wind charges.
- Beacon transparency: per-block flag consumed by beacon beam scan;
  enderman place-prohibition with enderman; end-crystal support
  whitelist {bedrock, obsidian} with end crystals; `infiniburn_end`
  with fire + End dimension. Each is one flag/whitelist at consumer
  time; adding schema fields now with no consumer is dead data.
- Feature replace-sets: ores/geodes/trees/structures/lava pools must
  exclude bedrock (`features_cannot_replace`) — enforce in each
  feature's replace predicate when it lands; terrain order currently
  protects the floor by construction, structures will not.

## 5. Architecture blockers

### B1. No dimension concept (blocks G8, G10, G12)

One world, Y -64..191, one terrain generator. Nether roof at 127 and
End void-floor absence are dimension properties, not block
properties. Bedrock parity beyond the Overworld floor waits on
dimension architecture (per-dimension height, generator, spawn and
void rules). Nothing in the bedrock row should hardcode dimension
assumptions meanwhile.

### B2. No tag schema (blocks G9, feature replace-sets)

`BlockProps` is a flat field row; Minecraft tags
(`wither_immune`, `features_cannot_replace`, ...) have no home.
Bedrock is the forcing example that tags are not derivable from
numeric fields (obsidian: dragon-immune yes, wither-immune no;
bedrock: both). Recommendation when first consumer lands: a static
tag set per block family in `zc-registry` (sorted `&[&str]` or bitset
over a closed tag enum), not per-state heap data. Do not build it
speculatively for bedrock alone.

### Non-blockers checked

State allocation (1 state, exists), tile/atlas (bundled), save format
(key round-trips), lighting (opacity 15 standard), meshing (opaque
cube), physics collision (full cube), redstone conduction (opaque
default), falling-block support, command replace/fill.

## 6. Open questions for owner

1. Creative breaking bedrock (Step 3): implement Minecraft behaviour,
   or keep bedrock unbreakable even in Creative as a world-integrity
   guard for the floor? (Recommend Minecraft behaviour; the floor is
   regenerable and creative is a sandbox.)
2. Void (Step 6): invisible safety floor forever, or real void damage
   once floors can be command-removed? Affects falling out of the
   world feel and entity cleanup.
3. Item row (Step 2): add now so `/give bedrock` and future
   pick-block work, accepting that a Survival player given bedrock
   can place permanent blocks (Minecraft-identical), or keep bedrock
   state-list-only?
4. `--` criteria for bedrock: row + floor + creative/item/spawn fixes
   (Steps 1-5) with Nether/End/boss consumers deferred to their
   systems — or does `--` wait for dimensions? (Recommend the former;
   the deferred items belong to other blocks'/systems' waves, same
   precedent as planks family shapes.)
5. Cave floor `CAVE_MIN_Y = -55`: leave (caves never approach the
   bedrock band, but deep caves end 4 layers early vs Minecraft), or
   deepen with a bedrock-excluding carver replace-set in a terrain
   wave?

## 7. Size estimate

Steps 1-2: one small commit (registry arm 3 lines + item row + exact
tests). Step 3: small, one signature threaded through sim input +
2 tests + viewer assert. Steps 4-5: tests only. Step 6: owner-gated,
small-medium (physics floor removal + damage timer + entity cleanup).
Deferred systems are their own waves; bedrock contributes one row and
three flags to each. No new states, tiles, or crates.
