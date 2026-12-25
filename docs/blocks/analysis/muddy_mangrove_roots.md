# muddy_mangrove_roots — deep analysis

Block-by-block parity programme. Sources: `mangrove_log.md` and
`mangrove_propagule.md` (sibling analyses, 26.1 dump facts),
Minecraft Wiki `Muddy Mangrove Roots` (fetched 2026-12-25),
Minecraft Wiki block-tag data for `#dirt` and the mangrove
grow-through tags, minecraftdocs.dev tree/root-placer notes
(verified against 26.3 there, so version-flagged below), and our
code as read for this analysis (registry 209 states, atlas 81/256
tiles). No ids claimed: this block needs **3 state ids, 1 item id,
2 tile ids** whenever the ledger allocates it.

Headline: this is the mangrove family's identity trap. It *looks*
like a log (rotated pillar, `axis x/y/z`, side/top textures) and is
made from roots, but mechanically it is a **dirt-family block**:
shovel-mined, opaque, non-flammable, not waterloggable, map colour
34 on every axis, supports saplings/propagules, and yields neither
planks nor (as far as the Wiki records) fuel or compost. Cloning
mangrove roots gives axe/filterLight-1/waterlogged/flammable;
cloning a log gives 2.0/2.0, flammability, fuel, stripping and a
planks recipe; cloning dirt/podzol gives the wrong hardness, blast,
map colour or drop. The row itself is small. The hard part is the
source chain: neither ingredient (`mud`, `mangrove_roots`) exists
yet, and the natural conversion is a side effect of the mangrove
root placer, which also does not exist.

## 1. Minecraft spec

### 1.1 Identity, states, physical row

`minecraft:muddy_mangrove_roots` (26.1 dump via `mangrove_log.md`
§1.4: block 59, states 165–167). Rotated pillar with one property:

| Property | Values | Default | Meaning |
|---|---|---|---|
| `axis` | `x`, `y`, `z` | `y` | east–west / vertical / north–south orientation |

Placement axis comes from the clicked face, exactly like a log:
top/bottom face → `axis=y`, east/west face → `axis=x`,
north/south face → `axis=z`. One item form (stack 64) places all
three states; breaking any axis drops that same item. There is no
`waterlogged` property — unlike plain mangrove roots, this block
cannot be waterlogged; placed into water it behaves as an ordinary
opaque cube and displaces the water cell.

| Field | Minecraft value | Notes |
|---|---|---|
| Hardness | **0.7** | highest hardness of any shovel-suitable block (Wiki) |
| Blast resistance | **0.7** | equal to hardness here; do not copy log blast 2.0 or dirt 0.5 |
| Tool | shovel speeds mining; **no correct-tool requirement** | hand and every wrong tool still drop the block |
| Drop | itself ×1, every axis | Fortune/Silk Touch/shears change nothing |
| Opacity / filterLight | opaque, **15** | plain roots are filterLight 1 — the central clone trap |
| Emission | 0 | not luminous |
| Shape / collision | full 1×1×1 cube | unlike mud, no sinking/short collision |
| Flammability | **not flammable**, does not catch fire from lava | ignite/burn odds 0/0; plain roots and logs burn |
| Map colour | **34 PODZOL, all axes** | single Wiki value; no log-style top/bark pair |
| Sound | dedicated `muddy_mangrove_roots` sound type | break/place volume 0.25 pitch 0.8, hit 0.0625/0.5, fall 0.125/0.75, step 0.0375/1.0 (JE Wiki) |
| Note-block instrument | default (harp) | plain roots are bass in JE — another roots-clone trap |
| Friction / push | 0.6 default / NORMAL | ordinary full cube; piston-movable, counts toward the 12 limit |
| Redstone / suffocation / spawn | opaque conductor, suffocates, valid spawn surface | inferred from full opaque cube; no exception recorded `[verify spawn exception on Mojang data pull]` |
| Gravity / random tick / replaceable | no / no / no | inert decorative soil block |
| Fuel / compost | none recorded on the Wiki page | plain roots are fuel 300 ticks + 30% compost; muddy roots list neither `[verify against item/fuel/compost registries before the row lands — absence-of-section inference]` |

Textures are a pillar pair: `muddy_mangrove_roots_side` on the four
faces parallel to the axis, `muddy_mangrove_roots_top` on the two
faces perpendicular to it. So `axis=y` shows top on up/down;
`axis=x` shows top on east/west; `axis=z` shows top on
north/south. No tint. Exact side-face UV rotation for lying axes
follows the vanilla pillar model and is part of the shared
lying-pillar UV debt (oak bark has the same gap) `[verify model
rotations when meshing is implemented]`.

### 1.2 Mining numbers (exact, and already reproducible by our formula)

Hardness 0.7 with no harvest gate. Wiki break times and the tick
equivalents our `break_ticks` formula
(`ceil(hardness × 30 / speed)`, harvestable) produces:

| Held | Speed | Seconds (Wiki) | Ticks |
|---|---:|---:|---:|
| hand / wrong tool | 1 | 1.05 | 21 |
| wooden shovel | 2 | 0.55 | 11 |
| stone shovel | 4 | 0.30 | 6 |
| copper shovel | 5 | 0.25 | 5 (no copper tools in our items yet) |
| iron shovel | 6 | 0.20 | 4 |
| diamond shovel | 8 | 0.15 | 3 |
| netherite shovel | 9 | 0.15 | 3 (not in our items yet) |
| golden shovel | 12 | 0.10 | 2 |

Explosion behaviour is the generic one: blast 0.7 destructibility
with JE loot decay 1/power — the decay half is a shared explosion
gap, not muddy-specific.

### 1.3 Tags and dirt-family consumers

JE block tags recorded on the Wiki data table: `dirt`,
`mineable/shovel`, `sniffer_diggable_block`. The `#dirt` membership
is load-bearing and pulls in a consumer set that neither roots nor
logs have:

- **Plant support**: saplings (all species), mangrove propagule,
  sugar cane, sweet berries, bamboo, flowers, grass/ferns,
  azalea and dead bush can be planted on it under each plant's own
  conditions (Wiki usage section + `#dirt` tag usage). For this
  programme the immediate consumers are the nine saplings and the
  standing propagule — muddy roots are in *both* support sets
  (unlike clay, which is propagule-only), so one support-predicate
  addition serves both.
- **Azalea growth** on muddy roots converts the support block into
  rooted dirt. JE saplings do **not** convert it to dirt when they
  grow — that conversion is Bedrock-only (Wiki, explicit); do not
  implement it.
- `#dirt` feeds `#enderman_holdable`, so endermen can pick it up
  (Wiki: an enderman holding muddy mangrove roots drops it on
  death), plus `#bamboo_plantable_on`, `#big_dripleaf_placeable`,
  `#azalea_grows_on`, carver/moss/sculk replaceable sets.
- `frogs_spawnable_on` member (grass block, mud, mangrove roots,
  muddy mangrove roots).
- `mangrove_roots_can_grow_through` and
  `mangrove_logs_can_grow_through` member: a later mangrove tree's
  root walk and trunk/branches may pass through (and overwrite)
  existing muddy roots. It is not an immutable obstacle to the
  feature that creates it.
- **Not** in `#logs`, `#logs_that_burn`, `#planks`, or
  `mineable/axe`: no planks recipe, no leaf-decay anchoring, no
  campfire/smoker log slot, no axe stripping. Leaves beside only
  muddy roots must still decay — the negative test matters because
  the block sits physically inside the root system.
- Item tags: `#dirt` item tag member. It is not an ingredient in
  any known crafting recipe (its only recipe is as the result,
  §1.4), and there is no reverse uncrafting into mud + roots.

### 1.4 Crafting

One recipe, shapeless, 2×2-grid legal:

```text
1 mud + 1 mangrove_roots  ->  1 muddy_mangrove_roots
```

Dump-verified in `mangrove_log.md` §1.4 (items 32 + 143 → 144).
Exact ingredients, no tag alternatives, result count 1. In our
recipe model that is `ingredients: [("zc:mud",1),
("zc:mangrove_roots",1)]`, `any_of: []`, `needs_table: false` —
expressible today, but both ingredient items are absent, so the
recipe cannot land meaningfully before the mud + roots rows.

### 1.5 Natural generation and mud conversion

Three sources, in decreasing order of programme relevance:

1. **Mangrove tree root placer** (worldgen mangrove swamp trees
   and player-grown propagules, same feature): root cells that
   land in / pass through **mud** are written as muddy mangrove
   roots instead of plain mangrove roots. This is a tree-feature
   write, not a block interaction:
   - placing mangrove roots by hand into or against mud does
     **not** convert anything;
   - water, time, and adjacency do not convert mud;
   - muddy roots never revert to mud or plain roots when the tree
     is removed;
   - mud does not count as landing-solid for the root walk, which
     is why roots can pass through and convert it
     (`mangrove_propagule.md` §1.6);
   - the muddy branch of the placer skips the above-root
     decoration, so muddy roots never receive the moss carpet
     plain roots can get (minecraftdocs.dev root-placer notes,
     verified there against 26.3 `[verify against 26.1 feature
     data]`).
   - The axis written by the placer is a provider detail not
     recorded in the Wiki or sibling analyses `[verify: default
     axis=y provider vs direction-of-walk axis, from Mojang
     configured-feature data or a JE test world — do not guess
     direction-based axes by intuition]`.
2. **Mangrove swamp biome**: the worldgen consequence of (1) —
   muddy roots at tree bases where roots intersect the mud floor.
   No separate ore-style placement feature.
3. **Trial chambers**: generates in some entrance rooms (Wiki).
   Structure placement, exact rooms and axis choices are
   structure-data details `[verify when structures land]`.

Renewable: yes, via propagule growth over mud and via the crafting
recipe once mud/roots are renewable.

## 2. ZaCraftntion today

- **The block does not exist**: no registry row, item, tile, pack
  entry, or recipe. Neither do its ingredients or source chain:
  no `mud`, no `mangrove_roots`, no mangrove log/leaves family, no
  mangrove swamp biome, no trial chambers. What exists around it:
  `mangrove_planks` (state 180) and the standing
  `mangrove_propagule` (199/203, stage-advance only, grows no
  tree). Registry is 209 states (`BUILTIN_COUNT`,
  `crates/zc-registry/src/builtin.rs:11`), atlas 81/256 tiles
  (`crates/zc-meshing/src/tiles.rs:7`) — capacity is not a
  constraint; sequencing is.
- **Naive-row traps in the props system**: `apply_minecraft_props`
  defaults (`builtin.rs:1109-1116`) give a bare new row blast 0.0,
  map colour 0, `SoundGroup::Stone`, and `drop = Some(key)`. For
  axis variants keyed `zc:muddy_mangrove_roots/axis_x` that drop
  key names a nonexistent item, so lying states would drop
  nothing (the oak/pale arms exist precisely to remap variant
  drops to the base item). Sight-opaque and spawn-surface defaults
  are already correct for an opaque full cube, as are friction
  0.6, push Normal, no fire/random-tick/gravity/replaceable.
- **Axis machinery is hand-cloned twice**: registry helpers
  (`oak_log_family*`, `pale_oak_wood_state`), sim clicked-face
  placement arms for oak and pale only
  (`crates/zc-sim/src/interaction.rs:116-136`), meshing end-face
  logic only inside the oak arm (`tiles.rs:197-215`; pale wood
  renders one tile on all faces), and the creative-inventory
  exclusion list hardcodes axis-variant ids
  (`crates/zc-ui/src/state.rs:191-214`). Muddy roots as a third
  clone repeats all four touchpoints; it must **not** be shoehorned
  into the proposed `WoodSpecies` descriptor (spruce_log §4.1) —
  it has no planks, fuel, stripping, flammability or axe mining.
  It wants a generic pillar/axis-family mechanism shared with
  logs, not a species row.
- **Support predicate excludes it**: `sapling_can_survive_on`
  (`builtin.rs:441-448`) is a hardcoded id list (dirt, grass
  +snowy, coarse dirt, podzol +snowy) with a comment that
  farmland/mycelium/mud/moss join later. Sim placement and
  behavior pop both consume it (`interaction.rs` sapling gate,
  `crates/zc-behavior/src/sapling.rs` `supported()`), so adding
  only the axis=y state would make saplings pop off lying muddy
  roots — all three states must join, ideally via a family helper
  or the tag/schema support set the sapling analyses already
  demand. There is no tag system at all today, so `#dirt`,
  enderman-holdable, sniffer, frog and grow-through memberships
  have nowhere to live except hardcoded predicates.
- **Mining/loot engines are ready**: `break_ticks`
  (`crates/zc-items/src/lib.rs:392-408`) reproduces the §1.2 table
  exactly from hardness 0.7 + `ToolTag::Shovel` +
  `requires_correct_tool=false`, and `resolve_loot`'s default arm
  returns `props.drop × 1` — correct once the props arm maps all
  axes to the base item key. Shovels exist (wood/stone/iron/
  diamond/gold); copper/netherite speeds are documented but not
  builtin items.
- **Recipe engine is ready, ingredients are not**: exact-ingredient
  shapeless recipes with `needs_table: false` already exist
  (coarse dirt, andesite). No `zc:mud` or `zc:mangrove_roots` item
  exists to reference; a recipe row pointing at missing keys would
  simply never match (`craft_first` resolves keys per attempt).
  One-key-craft priority is a live consideration: once mud + roots
  exist, holding both makes X craft muddy roots — acceptable while
  neither ingredient has a competing recipe, revisit when packed
  mud / mud bricks land.
- **Sound metadata cannot express it**: `SoundGroup`
  (`crates/zc-registry/src/lib.rs:200-222`) has Stone/Wood/Gravel/
  Grass/Sand/Glass/Metal/Leaves/BambooWood/Deepslate/CherryWood/
  None — no muddy-roots variant, and no note-block instrument field
  exists at all. No audio engine consumes the field yet, so this
  is data-only debt; the BambooWood/Deepslate/CherryWood precedent
  is to add the variant with the row rather than record a wrong
  group (Gravel-by-podzol-analogy or Wood-by-roots-analogy both
  misstate the data).
- **Textures**: Faithful `muddy_mangrove_roots_side.png` and
  `muddy_mangrove_roots_top.png` verified present in both
  `~/workspace/faithful-ref/f32` and `f64` block folders,
  unbundled; no entries in either pack's `pack.toml`, no tile ids,
  `tile_for_face` would return `MISSING`. Pre-coloured, no tint,
  no animation (unlike plain roots' animated side/top).
- **Growth/feature**: behavior grows oak only; the propagule
  stalls at stage 1 (`sapling.rs` stage-1 arm). No root placer,
  no mud conversion write, no mangrove biome or trial-chamber
  structure generation in terrain (5 biomes, oak trees). The
  conversion therefore has no caller even if the row lands.

## 3. Gap table

| # | Gap | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block existence | 3 axis states + item + 2 tiles | nothing | **High** for this block; S-sized row |
| 2 | Identity (dirt, not log/roots) | shovel, opaque 15, non-flammable, no waterlogging, map 34 all axes, harp, own sound | no row; every neighbouring template (roots/log/dirt/podzol/mud) is wrong in ≥3 fields | Medium — the field clones get wrong |
| 3 | Axis placement + meshing | clicked-face axis; top tile on axis-perpendicular faces | sim/meshing axis logic oak+pale hand-clones; muddy would place axis=y always and render MISSING | Medium |
| 4 | Variant drop + creative listing | all axes drop/list as one item | props default drop=key breaks lying axes; UI exclusion list hardcoded | Medium, silent-failure class |
| 5 | Plant support | saplings + propagule + cane/berries/bamboo/flowers on any axis | support id list excludes it; cane/berries/bamboo/flowers absent entirely | Medium — visible pop bug if row lands without it |
| 6 | Crafting recipe | 1 mud + 1 roots → 1, shapeless 2×2 | engine ready; both ingredient blocks/items absent | Medium — cluster sequencing |
| 7 | Mud conversion | root placer writes muddy roots through mud; no moss carpet on muddy branch; grow-through tags | no propagule tree, no root placer, no mud | **High** for natural source; feature wave |
| 8 | Biome / structures | mangrove swamp tree bases; trial-chamber entrances | 5 biomes oak-only; no structures | High for survival source; separate programmes |
| 9 | Tags/consumers | `#dirt` → enderman, azalea→rooted dirt, sniffer, frogs, replaceable sets | no tag system, no enderman/sniffer/frog/azalea | Low–Medium, shared |
| 10 | Sound/instrument metadata | dedicated sound type, harp | no `SoundGroup` variant, no instrument field, no audio | Low, record correctly now |
| 11 | Fuel/compost/planks negatives | none (fuel/compost `[verify]`); never planks, never leaf anchor | fields exist; risk is clone-derived wrong values + missing negative tests | Low, but exactly the drift class |
| 12 | Mining/piston/blast/spawn | §1.1–1.2 | engines done, species-agnostic | Low — data entry |

## 4. Parity plan

### 4.1 Row + axis mechanism (S; do not clone a third time)

1. **Generic pillar axis handling**, shared with oak/pale and the
   coming log descriptor: a small axis-family table or helper set
   (`state_for_axis`, `axis_of`, `is_family`) that sim placement,
   meshing end-face selection, props drop remapping and creative
   exclusion all consume. Muddy roots is the proof that axis
   families are not synonymous with wood species — if the spruce
   descriptor lands first, this block still needs the pillar
   mechanism beside it, not a `WoodSpecies` row. Fallback if the
   generic mechanism is deferred: one more hand clone, flagged as
   clone #3 with the same migration debt.
2. Registry: 3 states `opaque_cube(key, 0.7, ToolTag::Shovel)`
   with keys `zc:muddy_mangrove_roots` (axis=y, bare key per
   pale-oak convention), `zc:muddy_mangrove_roots/axis_x`,
   `zc:muddy_mangrove_roots/axis_z`; helper
   `muddy_mangrove_roots_state(axis)` with axis encoding 0=x,
   1=y, 2=z (existing log-helper convention) plus
   `is_muddy_mangrove_roots`.
3. Props arm (exact family prefix, before any generic arm can
   capture it): blast 0.7, map 34 all axes, sound new
   `SoundGroup::MuddyMangroveRoots`, ignite/burn 0/0,
   `requires_correct_tool=false`, drop
   `Some("zc:muddy_mangrove_roots")` for every axis,
   spawn_surface true, sight_opaque true. Nothing else — friction,
   push, random-tick, gravity, replaceable defaults are already
   Minecraft values.
4. Item: `block_item("zc:muddy_mangrove_roots", axis_y_state)` —
   fuel 0, stack 64. Explicitly **not** `fuel_block(..., 300)`
   (roots/log clone error) and no compost entry when composting
   lands, pending the §1.1 registry verification.
5. Meshing/packs: 2 tiles (side, top) from Faithful f32+f64 into
   both packs with `pack.toml` entries and License v4 hygiene as
   prior waves; `tile_for_face` returns top on the two
   axis-perpendicular faces, side elsewhere, no tint. Lying-axis
   side UV rotation joins the shared pillar-UV debt, recorded not
   silently approximated.
6. Sim: clicked-face axis via the generic pillar arm (top/bottom
   → y, east/west → x, north/south → z). Creative inventory lists
   the axis=y state once (descriptor-derived exclusion, or the
   hardcoded list extended with the two new ids as interim).
7. Support: all three states join `sapling_can_survive_on` (via
   `is_muddy_mangrove_roots`, not three literal ids), which
   simultaneously fixes true saplings and the standing propagule.
   Plain `mangrove_roots` must **not** join when it lands —
   negative test.

### 4.2 Recipe (with the mud + roots cluster)

8. When `zc:mud` and `zc:mangrove_roots` items exist: recipe
   result `zc:muddy_mangrove_roots` ×1, ingredients mud ×1 +
   mangrove_roots ×1, `needs_table: false`. No `any_of`, no
   reverse recipe, no planks recipe from muddy roots (negative
   test beside the roots one in `mangrove_log.md` §4.5).
   Sequencing recommendation: land muddy roots in the same wave
   as mangrove_roots (BLOCK-LIST 79–80 are adjacent) and pull mud
   forward with them, so recipe + support + conversion-input are
   testable together instead of shipping a creative-only row whose
   only survival source is a feature that does not exist.

### 4.3 Conversion + generation (feature/biome waves, separate owners)

9. Mangrove tree feature (`zc-trees` root placer per
   `mangrove_propagule.md` §4): root walk ≤5 out / ≤11 down,
   mud not landing-solid, root cells through mud written as
   muddy roots (axis per verified provider rule, §1.5), plain
   roots waterlogged in water, muddy branch skips moss-carpet
   decoration, existing muddy roots grow-through for both roots
   and logs, validate-then-commit with no partial tree on
   failure. Manual roots placement and adjacency must not
   convert — conversion lives only in the placer write path.
10. Mangrove swamp biome (mud floor, shallow water, tree density)
    and trial-chamber entrance placement are terrain/structure
    programme work; this block is data in both.
11. Tag consumers as their systems land: enderman holdable via
    `#dirt`, azalea support + rooted-dirt conversion, sugar
    cane/bamboo/sweet-berry/flower support, sniffer diggable,
    frog spawnable, carver/moss/sculk replaceable sets. Each is a
    membership row in whatever tag/schema system exists then;
    none blocks the block row.

`--` criteria proposal: 3 states + item + 2 tiles both packs +
clicked-face axis + axis-correct meshing + §1.1 props exact +
support on all axes + recipe craftable (ingredients present) +
negatives (no planks/fuel/leaf-anchor/waterlogging). Conversion,
biome, trial chambers, tag consumers and sound playback are
recorded deferrals with owners above — or hold `--` until the
propagule→tree→muddy-roots loop closes (§6 Q3).

### 4.4 Tests (exact assertions, when implemented)

- Rows: all 3 states hardness 0.7, blast 0.7, opacity 15,
  emission 0, FullCube + collision, `ToolTag::Shovel`,
  requires_correct_tool false, map 34 (x, y and z), ignite/burn
  (0,0), push Normal, spawn_surface true, drop =
  `zc:muddy_mangrove_roots` (including axis_x/axis_z — the
  default-drop trap), item fuel 0 / stack 64.
- Anti-clone drift: muddy row differs from mangrove roots in
  tool/opacity/flammability/waterlogging/instrument and from
  mangrove log in hardness/blast/tool/flammability/fuel/planks;
  assert the differing fields explicitly once those rows exist.
- Mining: hand 21 ticks drops 1; wooden shovel 11; stone 6;
  iron 4; diamond 3; golden 2; axe/pickaxe/hoe at hand speed 21
  and still drop 1.
- Placement: 6 clicked faces → axis y/y/x/x/z/z. Meshing: axis=x
  east/west = top tile, other four side; axis=z north/south =
  top; axis=y up/down = top. Both packs resolve side+top, not
  `missing`; no tint on any face.
- Support: oak sapling and standing propagule place and survive
  on axis x, y and z muddy roots; support removal pops with
  self-drop; (when roots land) sapling on plain mangrove roots is
  refused/pops. Oak sapling grown on muddy roots leaves the
  support block unchanged (JE, not Bedrock dirt conversion).
- Recipe: 1 mud + 1 mangrove_roots → 1 muddy roots in 2×2
  (no table); mud alone / roots alone / 2 mud → no craft;
  muddy roots → no planks; muddy roots not accepted as furnace
  fuel (when furnace lands).
- Leaves anchor negative: oak leaves beside only muddy roots
  decay (distance 7, random-tick), beside mangrove log do not.
- Water: placing into a water source yields the opaque block, no
  waterlogged state exists to assert; water does not flow through
  it.
- Feature (later wave): forced-RNG propagule growth over a mud
  floor converts exactly the root-path mud cells to muddy roots
  (axis per verified rule), leaves off-path mud untouched, puts
  no moss carpet on muddy roots, converts nothing when roots are
  placed by hand against mud, and a second tree grows through
  existing muddy roots per grow-through tags; same seed →
  identical world hash.

## 5. Architecture blockers

- **B1: axis families are hand-cloned.** Oak and pale each carry
  registry helpers + sim arm + meshing arm + UI exclusion ids.
  Muddy roots is clone #3 or the forcing case for a generic
  pillar mechanism. It cannot ride the `WoodSpecies` descriptor —
  dirt-family mechanics on a pillar shape is precisely the
  combination that descriptor does not model.
- **B2: no tag/support schema.** `sapling_can_survive_on` is a
  hardcoded id list; `#dirt` membership (support, enderman,
  azalea, replaceable sets) has no representation. This block
  adds three more ids to the list unless the support set becomes
  family/tag-driven as the sapling analyses demand. The
  propagule-vs-sapling support distinction (clay) is already
  waiting in the same predicate.
- **B3: source chain absent.** Recipe ingredients (mud, roots),
  conversion caller (root placer + propagule tree), biome and
  structures all missing. The row can ship creative-first, but
  survival parity is a cluster: roots (79) + muddy roots (80) +
  mud pulled forward + log/leaves + feature + biome.
- **B4: sound/instrument metadata.** Dedicated sound type needs a
  new `SoundGroup` variant (enum grows per family — Bamboo,
  Deepslate, Cherry precedent) or a move to data-driven sound ids;
  note-block instrument has no field at all. Data-only until
  audio, but recording Gravel/Wood now would bake in wrong data.
- **B5 (shared):** lying-pillar side UV rotation, explosion loot
  decay, copper/netherite tool speeds, compost/furnace consumers
  for the negative assertions, one-key-craft priority when mud
  gains competing recipes.
- Non-blockers checked: state-id space (209/65536), atlas
  (81/256, +2 tiles), save palette (explicit keys), lighting/
  physics/redstone (opaque full cube), mining/loot/recipe engines
  (exact numbers already reproducible), Faithful tiles both
  resolutions.

## 6. Open questions for owner

1. Cluster sequencing: land muddy roots with mangrove_roots
   (BLOCK-LIST 79–80) and pull `mud` forward so the recipe is
   craftable on landing (recommended), or strict list order with
   a creative-only row until mud's own wave?
2. Generic pillar/axis mechanism now (sim + meshing + UI +
   drop-remap shared with oak/pale), or clone #3 and migrate when
   the log descriptor lands? Muddy roots cannot use the species
   descriptor either way.
3. `--` scope: row + axis + support + recipe with
   conversion/biome/structures as recorded deferrals
   (recommended, cf. mangrove_log §6 Q2), or hold until the
   propagule tree converts mud in-game?
4. `SoundGroup::MuddyMangroveRoots` variant now (data parity,
   bamboo/deepslate/cherry precedent) or interim group until the
   audio wave designs sound ids?
5. Generated-axis rule and moss-carpet asymmetry: settle from a
   Mojang data-generator/worldgen pull (also settles fuel/compost
   registry absence and spawn-surface exception) before the
   feature wave, or accept Wiki + minecraftdocs (26.3) as
   sufficient?

## Uncertainty flags

- Fuel/compost absence is inferred from the Wiki page having no
  fuel/composting sections (plain roots' page has both) plus
  non-flammable dirt-family identity — `[verify]` against
  26.1 item/fuel/compost data before asserting fuel 0 as parity.
- Root-placer written axis (default-y provider vs walk-direction)
  is unrecorded in available sources — `[verify]`; do not encode
  direction-based axes by intuition.
- Moss-carpet skip on the muddy branch is from minecraftdocs.dev
  verified against 26.3, ahead of our 26.1 target — `[verify]`
  it holds in 26.1 configured features.
- Exact root-placer parameters (attempts, column patterns,
  landing rules) remain Mojang configured-feature data per
  `mangrove_propagule.md` §1.6 — not re-derived or guessed here.
- Spawn-surface/redstone-conductor/suffocation/friction/push are
  full-opaque-cube defaults with no recorded exception —
  `[verify]` on any Mojang properties pull.
- Trial-chamber entrance placement (rooms, axes, frequency) is
  structure data — `[verify]` when structures land.
- Side-face UV rotation for axis=x/z follows the vanilla pillar
  model; exact rotations `[verify]` against the model files when
  meshing/UV work lands.
- Enderman-holdable arrives via `#dirt` inclusion in
  `#enderman_holdable` (tag data), not a direct tag on the block
  page's table — membership chain recorded in §1.3.

## Size estimate

Row itself: **S** (3 states + 1 item + 2 tiles + props arm +
support addition, zero behaviour code if the pillar mechanism
exists; S–M as clone #3 across sim/meshing/UI). Recipe: **XS**
once mud + roots items exist. The real cost is shared and already
scoped elsewhere: generic pillar/descriptor migration **M**,
mud + roots cluster rows **S–M** (roots waterlogging/lattice is
the expensive half), mangrove tree/root-placer feature **L**,
mangrove swamp biome **L**, trial chambers **L**. This block
should ship as data in the roots cluster and earn `--` on
row/axis/support/recipe criteria, with conversion closing behind
it in the feature wave.
