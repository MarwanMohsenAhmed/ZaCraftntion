# crimson_nylium — deep analysis and exact-parity plan

Block: `minecraft:crimson_nylium` → ZaCraftntion
`zc:crimson_nylium`, state **880**, tiles **422** top / **423**
side (netherrack tile underneath). Analysed in the working tree
with the row landed concurrently by the parent wave (uncommitted
at analysis time; this file audits that landed row, no ids
claimed). Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
local dumps (block/item rows read directly), Minecraft Wiki
`Crimson_nylium` (map colour, bone-meal spread, decay, tags).
Conflict order: official > structured dump > Wiki. The dump
carries no behaviour, map colour, sound, or tag data, so those
are Wiki-sourced.

## 0. Verdict in one paragraph

The landed row is a correct-looking inert cube, not yet nylium.
Exact today: one opaque full cube at state 880, hardness/blast
**0.4/0.4**, pickaxe-fastest, Faithful top/side tiles in both
packs with netherrack underneath, stack-64 block item, normal
piston push, friction 0.6. Wrong or missing is everything that
makes the block itself: **mining must drop netherrack** (only a
Silk Touch pickaxe drops nylium — ours drops itself, freely
renewable by hand), the **any-pickaxe harvest gate** is absent
(hand/wrong tool must drop nothing), map colour landed **28**
vs Minecraft **52 CRIMSON_NYLIUM**, sound is generic `Stone`
vs the dedicated nylium type, **bone-meal spread** (netherrack
adjacent to nylium + bone meal → nylium) does not exist because
bone meal is an inert material item with no use-on-block seam,
**bone-meal vegetation sprouting** on nylium itself cannot
happen (crimson fungus/roots/nether sprouts blocks do not
exist), **random-tick decay** back to netherrack under an
opaque cover is absent (`random_tick` false, behaviour dispatch
names only grass), mushroom/fungus support at any light level
has no consumer, and there is no survival source at all (no
Nether, no crimson forest, no bastions, no enderman). `--`
held until drop + gate + map fix, bone-meal spread, and decay
land; vegetation sprouting and generation are recorded system
deferrals.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids:
block id 875 (26.1) / 873 (1.21.11), **1 state** (no
properties; 26.1 state 20974), hardness **0.4**, resistance
**0.4**, filterLight **15**, emitLight 0, transparent false,
material `mineable/pickaxe`, stack 64, renewable. The dump's
drop list is item id 360 (26.1) = **netherrack**, confirming
the normal-mining drop. `harvestTools` lists all seven
pickaxes (wooden through netherite, copper included), i.e. an
any-pickaxe harvest gate with no minimum tier — the same gate
shape as netherrack itself, not an iron/diamond gate.

Wiki infobox: flammable No, does not catch fire from lava,
**map colour 52 CRIMSON_NYLIUM** (dedicated colour, rgb
189,48,49 — not dye red 28 and not netherrack's 35 NETHER),
note-block instrument default (harp) `[verify]`, dedicated
**nylium sound type**. Full opaque cube: collision, targeting,
and light occlusion are the unit cube; redstone conductor by
opacity, piston push reaction normal, mobs stand/spawn on it
subject to biome rules.

Breaking: pickaxe is required for any drop; hand and non-
pickaxe tools break it slowly and drop nothing. Any pickaxe
tier harvests — wooden is enough.

Textures: crimson top, netherrack side with a crimson fringe
at the top edge, plain netherrack bottom. No ambient particles
(unlike mycelium's spores).

Tags (Wiki): `nylium`, `mushroom_grow_block`,
`enderman_holdable`, `mineable/pickaxe`. The warped sibling is
the same machine with map colour 53 WARPED_NYLIUM `[verify]`
and warped vegetation; it landed concurrently at state 881
with the same gaps (map landed 58).

### 1.2 Obtaining

- Mining with a pickaxe **without Silk Touch** drops **1
  netherrack**. Only a Silk Touch pickaxe drops the nylium
  block itself. No pickaxe → nothing. There is no recipe.
- Natural source is the crimson forest biome in the Nether,
  where it forms the surface. Bastion remnant hoglin-stable
  chests contain 2–7 at 22.8%. Endermen can pick it up and
  drop the held block when killed.
- Renewability is by **bone-meal spread** (§1.3): one
  silk-touched block plus bone meal converts arbitrary
  netherrack, which is the survival loop. Netherrack that
  spawns floating at Nether portals makes it renewable even
  without a forest.

### 1.3 Bone-meal spread (the identity)

Nylium does **not** spread by random tick like grass/mycelium.
Spread is player-driven:

- Using bone meal on **netherrack** that is adjacent to
  crimson nylium converts that netherrack into crimson
  nylium, provided the cell above the netherrack is air.
  "Adjacent" includes diagonals `[verify exact neighbourhood
  against decompiled source — Wiki says "next to or adjacent
  to"]`.
- A dispenser firing bone meal directly into such netherrack
  does the same.
- If both crimson and warped nylium are adjacent, the result
  is an equal-chance coin flip between the two types.
- Bone meal is consumed on success; on netherrack with no
  adjacent nylium (or no air above) nothing happens.

### 1.4 Bone-meal vegetation sprouting

Using bone meal on crimson nylium itself (air above required)
makes **9 placement attempts in a 5×5 area** centred on the
target, triangular distribution, replacing air where
vegetation can legally sit on nylium below. Crimson nylium
sprouts mostly crimson-forest vegetation — crimson roots,
crimson fungus, nether sprouts, weeping vines `[verify exact
weights]` — with the opposite type's fungus occasionally
appearing. Warped nylium mirrors this with warped roots/
fungus/twisting vines and more nether sprouts. This is the
renewable source of the whole crimson vegetation set.

### 1.5 Decay (random tick)

Like grass and mycelium, nylium **decays into netherrack** on
random ticks when an opaque block sits directly above it.
Two asymmetries vs grass/mycelium are pinned negatives:

- It does **not** decay under water or lava (fluid cover does
  not kill it — the opposite of the grass rule).
- It **does** decay when covered with snow.

There is no light-level term in the decay rule as documented
`[verify against decompiled source]`; the trigger is the
opaque cover itself. Decay is the reason nylium floors under
furniture/pillars revert, and re-spreading needs §1.3.

### 1.6 Support and growth consumers

- Red/brown mushrooms can be placed and spread on nylium at
  **any light level** (the `mushroom_grow_block` tag, shared
  with mycelium/podzol); huge mushrooms grow from bone meal
  on mushrooms planted on nylium.
- Crimson fungus planted on crimson nylium grows into a huge
  crimson fungus with bone meal; the fungus must match the
  nylium type — bone meal on warped fungus over crimson
  nylium is not even consumed. Huge-fungus growth is the
  renewable crimson stem/wart/shroomlight source.
- Crimson roots, nether sprouts, and weeping vines sit on
  nylium as their natural support.
- Enderman-holdable; hoglin/piglin biome spawning belongs to
  the crimson forest biome, not the block.

## 2. Current ZaCraftntion behaviour

Landed concurrently in the parent wave (uncommitted at
analysis time):

- `crates/zc-registry/src/builtin.rs`: state **880**
  `opaque_cube("zc:crimson_nylium", 0.4, ToolTag::Pickaxe)`;
  props arm sets blast 0.4, **map_color 28**, `SoundGroup::
  Stone`. No `tool_tier`/`requires_correct_tool`, no `drop`
  override, no `random_tick`. Warped sibling state 881, map
  58, same shape.
- `crates/zc-meshing/src/tiles.rs`: tiles 422 top / 423 side,
  `Direction::Down => NETHERRACK` — the three-face treatment
  is correct. Faithful tiles copied into both packs.
- `crates/zc-items/src/lib.rs`: stack-64 `block_item` exists.
  No loot arm names nylium, so `resolve_loot` falls through
  to the schema self-drop.
- Bone meal exists only as `material("zc:bone_meal")` plus a
  9-bone-meal recipe ingredient; there is no use-on-block
  seam anywhere (`try_place` still hard-codes the lever), so
  neither spread nor sprouting is expressible.
- Behaviour random-tick dispatch names grass (and leaves/
  saplings/plants/wheat/farmland); nylium has `random_tick`
  false and no decay arm. The grass module's cover rule
  (fluid cover kills, brightness < 4) is the wrong rule to
  clone here (§1.5 asymmetries).
- No crimson fungus, crimson roots, nether sprouts, weeping
  vines, huge-fungus growth, mushroom support predicate
  naming nylium, enderman, Nether dimension, crimson forest
  generation, or bastion loot. Creative/`/give`-only today.

## 3. Gap table

| # | Aspect | Minecraft | ZaCraftntion | Severity |
|---|--------|-----------|--------------|----------|
| 1 | Normal drop | netherrack; self only via Silk Touch | drops itself always | identity bug |
| 2 | Harvest gate | any pickaxe required, else nothing | no gate; hand harvests | data bug |
| 3 | Map colour | 52 CRIMSON_NYLIUM | 28 (dye red clone) | data bug |
| 4 | Sound | dedicated nylium type | generic Stone | minor |
| 5 | Bone-meal spread | netherrack + adjacent nylium + air above → nylium; 50/50 if both types | no use seam, bone meal inert | identity absent |
| 6 | Bone-meal sprouting | 9 attempts, 5×5, crimson vegetation | vegetation blocks absent | identity absent |
| 7 | Decay | random tick → netherrack under opaque cover; not under fluid; yes under snow | never decays | identity absent |
| 8 | Mushroom/fungus support | any light; huge fungus type-matched | no consumers exist | deferred system |
| 9 | Survival source | crimson forest, bastions, enderman | none; creative-only | deferred system |
| 10 | Pin tests | — | zero | minor |

## 4. Dependency-ordered plan

1. **XS data pass (now, no systems needed):** props arm gains
   `tool_tier = Wood`, `requires_correct_tool = true`,
   `drop = Some("zc:netherrack")`, map colour 28 → **52**
   (warped sibling 58 → 53 `[verify]` in the same pass).
   Silk Touch self-drop waits on the enchantment context;
   until then the netherrack drop is the honest default, same
   as mycelium→dirt. Add pin tests: gate, drop key, map
   colour, hardness/blast, three-face tiles.
2. **Decay arm:** set `random_tick = true`; add a nylium arm
   in `zc-behavior` beside `grass.rs` — opaque cover above →
   revert to netherrack, with the fluid-cover negative and
   snow-cover positive pinned by tests. Do not reuse
   `can_survive` (its fluid/brightness terms are grass rules).
   Shared descriptor for crimson/warped (result block is
   netherrack for both; only the source state differs).
3. **Use-on-block seam + bone meal:** the shared seam doors/
   beds/furnace/composter wait on. Bone meal on netherrack:
   scan the neighbourhood for nylium, require air above,
   convert (coin flip if both types, caller-seeded RNG),
   consume one. Dispenser route recorded for the dispenser
   wave, not faked now.
4. **Vegetation set + sprouting:** crimson fungus/roots,
   nether sprouts, weeping vines (and warped mirrors) as
   cross/support-gated blocks first; then bone meal on
   nylium = 9 triangular attempts in 5×5 with the pinned
   weight table `[verify weights before coding]`.
5. **Huge fungus growth:** bone meal on type-matched fungus
   over nylium → stem/wart/shroomlight structure; needs the
   tree-placer work, recorded not scheduled here.
6. **Generation:** Nether dimension + crimson forest surface
   + bastion loot + enderman holdable, with the dimensions
   wave. No fake overworld band.

## 5. Owner questions

- `--` criteria: recommended after steps 1–3 (drop/gate/map,
  decay, bone-meal spread) with sprouting/generation as named
  deferrals, or held until sprouting lands too?
- Creative-only Nether blocks class (nylium, soul soil,
  shroomlight, crying obsidian…): keep landing rows ahead of
  the Nether, as now, or pause the class until dimensions?
- Exact bone-meal neighbourhood (face-adjacent only vs
  including diagonals) and sprouting weights are `[verify]`
  against decompiled/generator data before step 3/4 code —
  flagged, not guessed.
