# brown_mushroom — deep analysis and exact-parity plan

Block: `minecraft:brown_mushroom` → ZaCraftntion `zc:brown_mushroom`,
state **641**, tile **179**. Analysed at HEAD `c76ee01` (registry
650 states, tiles 189/256; landed wave 22, `1766445`).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items/recipes read directly), Minecraft Wiki
`Brown Mushroom` (light/support/spread/bone meal/map colour/
compost; page crawled 2026-12-25, includes upcoming-JE 26.4
notes, flagged where version-sensitive). Conflict order:
official > structured dump > Wiki. The dump has no map colours,
support rules, spread, or compost chances, so those are
Wiki-sourced.

## 0. Verdict in one paragraph

The cross-plant skeleton is right — single state, hardness/blast
**0/0**, no collision, opacity 0, grass sound, push Destroy,
stack-64 self-dropping item, Faithful tile in both packs — but
the block's actual identity is missing or wrong in four places.
**(1) It does not emit its light:** Minecraft brown mushroom is
luminous **1** (dump `emitLight: 1` in both versions, the only
small plant that glows; red mushroom emits 0), ours reuses
`sapling_def` with `emission: 0`, so it is dark — XS fix, the
lighting engine already consumes `def.emission`. **(2) Map
colour is 34, Minecraft is 26 COLOR_BROWN** — cloned from the
flower batch's dye guesses. **(3) The light/support rules are
absent:** Minecraft planting requires a full-top-surface block
below, light **below 13**, and not directly under sky, unless
the support is podzol/mycelium/nylium (any light); a neighbour
change at light ≥13 pops it with its drop. Ours has no placement
gate at all (`try_place` gates saplings only), and the scheduled
support check accepts only sapling soil or any opaque block —
no light test, no sky test, no podzol/mycelium exemption (those
blocks don't exist yet), and popping is **lootless** (only dead
bush drops in `step_ground_plant`). **(4) No spread, no bone
meal, no generation, no consumers:** `random_tick` is false and
`random_tick` dispatch has no mushroom arm, so the 4%-per-random-
tick spread never happens; there is no bone-meal item/use system
or huge-mushroom blocks; terrain generates no mushrooms and has
no swamp/taiga/mushroom-fields biomes; and none of mushroom stew,
suspicious stew, rabbit stew, fermented spider eye, bowl, sugar,
spider eye, composter (65%), or flower pot exists — the item is
creative/`/give`-fed and dead-ends. Also `replaceable: true` is
wrong: the Wiki tag list is only `enderman_holdable`, mushrooms
are **not** replaceable like short grass, so placing a block into
one should refuse, not silently overwrite it lootless. `--` held
until emission + map + placement/light/pop rules + spread land
with pin tests; generation/bone-meal/stew/compost recorded as
loop deferrals (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 block 172 / state 2336, 1.21.11 block 171 /
state 2135, identical): single state, no properties, hardness
**0.0**, resistance **0.0**, filterLight **0**, **emitLight 1**,
transparent true, boundingBox `empty` (no collision), stack 64,
drops itself. Wiki infobox agrees and adds: tool any (instant
mine by hand, 0.05 s), **flammable No, does not catch fire from
lava** (unlike the flowers it landed with — flammability odds
must stay 0/0), **map colour 26 COLOR_BROWN** (rgb 102,76,51),
note-block instrument default harp, sound type `grass` (Mojang
has stated the grass sound on a fungus is not a discrepancy to
fix — do not "correct" it to a fungus sound). Block tags:
`enderman_holdable` only — notably **not** `replaceable`, not
`replaceable_by_trees`. Model: cross quads, untinted pre-coloured
texture. In a flower pot it does **not** emit light (potted form
is a separate block).

### 1.2 Light — three different thresholds, do not conflate

- **Emission:** light level **1** from the block itself.
- **Planting/survival:** on ordinary support, light at the
  mushroom must be **below 13** (≤12) **and** it must not be
  directly underneath the sky (sky visibility, not just the
  light value — a mushroom under a glass roof at noon still
  fails). On **podzol, mycelium, or nylium** it can be planted
  and stays at any light, including full skylight (the
  `overrides_mushroom_light_requirement` family).
- **Pop condition:** when a neighbouring block changes state and
  the mushroom is *not* on an override support and light is
  **13 or higher**, it breaks instantly **and drops as an item**.
  Same for support moved/destroyed and fluid flowing over it.
  Note the asymmetry: nothing pops it merely because time passes
  or light rises without a neighbour update — the check is
  update-driven.
- **Spread:** only in light **13 or lower** (≤13 — one level
  more permissive than planting; a mushroom that would pop on
  update at 13 can still spread at 13 until an update arrives).
- **Bone meal:** proper-soil list (§1.5) at light **12 or
  below**, or override support at any light.
- Version flag: Wiki marks the below-13 planting rule
  *until JE 26.4*, where the light requirement for placement is
  being removed (with generation compensations). Our target data
  is 26.1, so implement the ≤12 + no-sky rule; record the 26.4
  change so a future data bump revisits it deliberately instead
  of drifting.

### 1.3 Support

Plantable on any block with a **full top surface** (sturdy-face
rule), *not* only dirt-family soil and *not* only opaque blocks:
stone, planks, crafting table, furnace, chest, pumpkin, glass
(full cube) all qualify in darkness; top surfaces of **slabs
and stairs do not**, even full-looking ones. This is the
opposite shape from short grass (soil identity) — mushroom
support is a *geometry* predicate (full sturdy top face) plus
the light rule, with podzol/mycelium/nylium as light-exempt
special cases. Generation likewise places it on nearly any
block type, including on logs (fallen trees, up to 2).

### 1.4 Spread (random tick)

On a random tick: **4%** chance to attempt spread, only if
**fewer than five brown mushrooms** (same type — red does not
count against brown) exist in the **9×9×3** volume centred on
the source, and only in light ≤13. Java algorithm: five weighted
offset iterations from a walking position — each iteration picks
x ∈ {−1,0,1} at 33/33/33%, y ∈ {−1,0,1} at 25/50/25%, z like x;
if the landing cell is a valid mushroom position it becomes the
new walking position, else the walk stays; on the fifth
iteration a valid landing cell receives the new mushroom. Net
effect: most spreads land within 1–2 blocks, diagonal up/down
included, rare long jumps (≈0.002% for exactly 5 away at same
Y). "Valid" = air/replaceable target over a full-top support
satisfying the planting light rule [verify exact validity
predicate against decompiled `MushroomBlock` before pinning —
in particular whether the target cell may be a replaceable plant
and whether sky visibility is tested at the target]. Both
colours spread at the same rate regardless of light level
(within the ≤13 gate). This is the farm identity: a starter
patch self-replenishes up to the density cap.

### 1.5 Bone meal → huge brown mushroom

Bone meal on a brown mushroom: **40%** success per use
[Wiki huge-mushroom page], provided the support is grass block,
dirt, coarse dirt, rooted dirt, mud, muddy mangrove roots, moss
block, or pale moss block at light ≤12 — or podzol/mycelium/
nylium at any light — **and** no solid blocks within **5 blocks
directly above**. Note this soil list is *narrower* than
planting support (stone/glass plant fine but never grow) and
different from sapling soil. Huge brown mushroom: flat parasol
cap, normally 5–7 tall, 1/12 chance of double-height-minus-1
(9/11/13); cap blocks drop **0–2 brown mushrooms** each when
broken (Fortune does not affect mushroom drops in any form),
silk-touch collects the mushroom blocks themselves. Small
mushrooms never grow huge on their own — bone meal only
(dispenser-applied bone meal also works, same 40%).

### 1.6 Obtaining and generation

Instant mine by hand/tool, drops itself; support-loss, fluid,
and light-pop all drop the item (§1.2). Natural generation:
poorly lit areas (light ≤12), each chunk **25%** chance of a
brown-mushroom random patch (red is 12.5%); surface generation
in swamp under trees, old-growth spruce/pine taiga, mushroom
fields; anywhere in the Nether (including Nether roof patches
in JE); woodland-mansion mushroom-farm rooms; fallen trees.
No underground generation since 1.18. Mob loot: shearing a
brown mooshroom drops 5 (and converts it to a cow), shearing a
bogged drops 2 mushrooms (either colour), enderman holding one
drops it. Wandering trader sells 3 for 1 emerald (6%).

### 1.7 Consumers (item identity)

Dump-verified recipes (26.1 and 1.21.11 identical):
- **Mushroom stew:** 1 brown + 1 red + 1 bowl → 1. (Wiki page
  currently shows "any combination of brown/red/shelf" — that
  is a newer-version/shelf-mushroom change; the 26.1 dump still
  requires one of each. Dump wins for our target; flag on data
  bump.)
- **Suspicious stew:** 1 brown + 1 red + 1 bowl + 1 small flower
  (17 flower variants in dump) → 1, status effect determined by
  the flower. Same any-combination caveat as above.
- **Rabbit stew:** cooked rabbit + carrot + baked potato +
  mushroom (brown *or* red, two dump variants) + bowl.
- **Fermented spider eye:** brown mushroom + sugar + spider eye
  → 1. **Brown specifically** — red cannot substitute; this is
  the brewing chain (weakness/slowness/invisibility/harming).
- **Composter: 65%** chance to raise level by 1 (same both
  colours; higher than flowers' 30/50%).
- Flower pot decoration (no emission when potted, §1.1).
- Not edible raw. No fuel value.

## 2. Current ZaCraftntion state (HEAD `c76ee01`)

- **Registry:** state 641 via `sapling_def("zc:brown_mushroom")`
  (`builtin.rs:2167`): Cross shape, Cutout, opacity 0,
  **`emission: 0`**, hardness 0, no collision. Props arm
  (`builtin.rs:2611`): blast 0, **map_color 34**, Grass sound,
  push Destroy, spawn_surface false, **`replaceable: true`**,
  ignite/burn left at default 0 (correct), `random_tick` left
  false. Red mushroom (642) shares the def and a flower props
  arm (map 28) — correct emission 0 for red, which is exactly
  why the shared `sapling_def` hides brown's emission bug.
- **Item:** `block_item("zc:brown_mushroom", 641)` stack 64,
  self-drop via schema default. No recipes reference it; bowl,
  sugar, spider eye, stews, fermented spider eye items do not
  exist (grep: zero hits). No compost field on items (compost
  data exists only inside `LEAVES_SPECIES`).
- **Placement:** `try_place` (`zc-sim/src/interaction.rs`) gates
  saplings on soil but has **no ground-plant/mushroom gate** —
  brown mushroom places floating, on stone in full sun, anywhere
  replaceable. And because its own props say replaceable,
  placing another block into its cell overwrites it lootless.
- **Support pop:** `step_ground_plant` (`zc-behavior/src/lib.rs:810`)
  treats 641/642 as mushrooms: survives on sapling soil **or any
  opacity-15 block below**. No light test, no sky test, no
  override-soil exemption (podzol exists as a block — check
  whether it is in `sapling_can_survive_on`; mycelium/nylium do
  not exist), glass/leaves/roots supports wrongly pop, and the
  pop drops **nothing** (only state 623 dead bush pushes a drop).
- **Spread/growth:** `random_tick` dispatch handles leaves,
  saplings, grass only; mushroom `random_tick` prop false. No
  bone-meal item or use-on-block system; no huge mushroom
  stem/cap blocks; no flower pot; no composter.
- **Generation:** `zc-terrain` has no mushroom feature and none
  of swamp/taiga/mushroom-fields biomes (Ocean/Plains/Forest/
  Desert/RockyHills); caves get no mushrooms either. Survival
  source: none. Creative/`/give` only.
- **Tiles:** 179, Faithful 32x+64x bundled, untinted (correct —
  texture is pre-coloured). Zero tests name brown_mushroom.

## 3. Gap table

| # | Aspect | Minecraft | Ours | Severity |
|---|--------|-----------|------|----------|
| 1 | Emission | 1 | 0 (shared sapling_def) | **High, XS** |
| 2 | Map colour | 26 COLOR_BROWN | 34 | Low, XS |
| 3 | Replaceable | No (enderman_holdable only) | Yes — silent lootless overwrite | Medium, XS |
| 4 | Placement gate | Full-top support + light ≤12 + no sky, or override soil | None — places anywhere | **High** |
| 5 | Support predicate | Full sturdy top face (glass/stone/table ok; slab/stair top no) | Sapling soil or opacity 15 (glass pops, slab-top may pass) | Medium |
| 6 | Light/sky pop | Neighbour update at light ≥13 (non-override) pops **with drop** | No light/sky test; pop lootless | **High** |
| 7 | Support-loss/fluid pop loot | Drops item | Drops nothing | Medium |
| 8 | Spread | Random tick 4%, <5 same-type in 9×9×3, light ≤13, 5-step weighted walk | Absent (random_tick false, no arm) | **High** (farm identity) |
| 9 | Bone meal → huge | 40%, narrow soil list, light ≤12/override, 5 clear above; cap drops 0–2 | No bone meal, no huge blocks | Deferred system |
| 10 | Generation | 25%/chunk dark patches; swamp/taiga/mushroom fields; Nether | None; biomes absent | Deferred system |
| 11 | Stew/suspicious/rabbit/fermented recipes | Dump-verified (§1.7) | Items absent | Deferred items |
| 12 | Compost | 65% | No composter, no item compost field | Deferred |
| 13 | Flower pot / enderman / mooshroom / trader | Exist | Absent | Deferred |
| 14 | Static row otherwise | 0/0, cross, no collision, grass sound, push Destroy, non-flammable, stack 64, self-drop | Matches | ✓ |

## 4. Plan (dependency order)

1. **XS data fixes (one commit, with red-mushroom anti-clone
   pins):** dedicated def or emission parameter so brown gets
   `emission: 1` and red stays 0 (do not raise `sapling_def`
   globally — every flower would glow); map_color 34 → **26**;
   `replaceable: false` for both mushrooms; assert ignite/burn
   stay 0/0. Lighting engine already propagates emission, so
   this is data-only. Pin: registry emission brown 1 / red 0,
   map 26, replaceable false, flammability 0.
2. **Support + light predicate (registry/behavior):** one
   shared `mushroom_can_survive(world, pos, support)` used by
   placement, pop, and spread-target validity: support has full
   sturdy top face (needs a face-sturdiness notion — today only
   opacity/shape exist; approximate with FullCube shape +
   has_collision and record slab/stair/glass edge cases until a
   real sturdy-face table lands [verify glass/leaves/roots
   against decompiled `isFaceSturdy`]), **or** support is
   override soil (podzol now; mycelium/nylium when they land);
   light at pos ≤12 and no sky visibility unless override.
   Sky visibility needs a heightmap/sky-light query at the cell
   (sky light 15 at pos is the practical proxy — record the
   glass-roof deviation). Effective light must use
   `max(block, sky − darkening)` like grass spread, so a
   mushroom planted at night in the open pops on the first
   neighbour update after dawn, matching Minecraft's
   update-driven check.
3. **Placement gate + pop loot:** `try_place` refuses mushroom
   placement failing the predicate (same refusal shape as
   sapling gate); `step_ground_plant` mushroom arm uses the
   predicate and pushes `("zc:brown_mushroom")` / red equivalent
   into `outcome.drops` on pop — support-loss, fluid wash, and
   light-pop all pay the item. Replacement-overwrite path
   disappears with `replaceable: false` (gap 3), keeping
   lootless-overwrite impossible rather than special-cased.
4. **Spread:** set `random_tick: true` on both mushrooms, add
   mushroom arm to `random_tick` dispatch: 4% roll via caller
   RNG, count same-state in 9×9×3 (<5 to proceed), light ≤13
   gate, five weighted-walk iterations with the §1.4 offsets,
   target validity = predicate from step 2 (air target only
   until replaceable-target semantics verified). Deterministic
   under seeded RNG like sapling/grass. This makes the farm
   loop real with zero new blocks.
5. **Consumers when their systems land (recorded, not faked):**
   bowl + mushroom stew (brown+red+bowl) and suspicious stew
   (+flower, effect-by-flower needs status-effect data on the
   item stack) with the food system; fermented spider eye with
   sugar/spider-eye/brewing; compost 65% needs an item-side
   `compost_chance` field (leaves descriptor field does not
   generalise — put it on `ItemDef` when composter lands);
   bone meal + huge mushroom stem/cap blocks as one feature
   wave (40% roll, §1.5 soil/light/clearance, cap loot 0–2,
   Fortune-immune); generation with swamp/taiga/mushroom-fields
   biomes + dark-patch feature (25%/chunk) — do not scatter
   mushrooms into current biomes as a fake source.
6. **Pin tests:** emission/map/replaceable/flammability data;
   placement refused at light 13 open sky, allowed at 12 under
   roof, allowed at 15 on podzol, refused on slab top and
   floating; pop-with-drop on support break and on neighbour
   update after light rises to 13, no pop on podzol at 15;
   spread: seeded-RNG distribution smoke (lands within walk
   bounds, never at density ≥5, red does not block brown,
   no spread at light 14, spreads at 13); stew recipe exactness
   when items land (brown+brown refused under 26.1 rules).

## 5. Architecture blockers

- **Face sturdiness** does not exist as data: support rules
  across the programme (mushroom full-top, rail rim-top, plant
  soils) keep approximating with opacity/shape. A per-face
  sturdy table on `BlockDef` (or derived from shape extents)
  is the shared fix; mushroom is a clean first consumer because
  its rule is purely geometric.
- **Sky visibility** query: only sky-light values exist; the
  no-sky planting rule needs `canSeeSky` semantics distinct
  from light level (glass roof). Heightmap exists in zc-world —
  expose "pos above heightmap" as the query and record the
  transparent-roof deviation until then.
- **Use-on-block** (bone meal) still absent programme-wide;
  huge mushroom waits on that seam, same as dispenser/sponge
  immediate-update family. Do not fake with a viewer intercept.
- **Item metadata** for suspicious-stew effect and compost
  chance: `ItemDef` has neither field; both arrive with their
  systems, values pinned here (65%, effect-by-flower).

## 6. Owner questions

- Q1: `--` after steps 1–4 (data + light/support/pop + spread)
  at family criteria, with generation/bone-meal/stew/compost as
  recorded deferrals — or hold until a survival source exists?
  (Recommend: family criteria; spread makes it renewable from
  one creative-fed mushroom, but the *source* loop is still
  absent, so holding is defensible.)
- Q2: Implement the ≤12 + no-sky planting rule (26.1 target)
  knowing JE 26.4 removes the light requirement — or jump
  straight to 26.4 semantics? (Recommend 26.1 rule; revisit on
  data bump, generation numbers change with it.)
- Q3: Stew recipes per 26.1 dump (brown+red required) vs Wiki
  current text (any combination incl. shelf)? (Recommend dump;
  shelf mushroom does not exist here yet.)
- Q4: Sturdy-face table now (shared with rails/plants) or
  FullCube approximation with recorded deviations?
  (Recommend approximation in the mushroom wave, table when
  rails land.)

Uncertainties flagged, not asserted: spread target-cell validity
(replaceable plants, sky test at target), glass/leaves/roots
sturdy-face verdicts, huge-mushroom exact cap geometry (needs
configured-feature data), 26.4 light-rule final form.
