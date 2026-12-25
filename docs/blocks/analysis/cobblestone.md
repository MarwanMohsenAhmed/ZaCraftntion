# Cobblestone — deep analysis and parity plan

Block: `minecraft:cobblestone` → ours `zc:cobblestone`, state id **7** (append-only, never renumber).
Status: **studied** (this report). Not yet implemented to parity.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json`/`items.json`/`blockCollisionShapes.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
[Cobblestone](https://minecraft.wiki/w/Cobblestone) and [Fluid](https://minecraft.wiki/w/Fluid)
(crawled 2026-12-25), our code as cited per claim.

## 1. Minecraft spec (exact)

### Identity and states
- One block, **one state, no properties** (`states: []`, min=max=default state id 14 in 26.1 data).
  No facing, no waterlogged variant (full cube, cannot be waterlogged).
- Item: stack 64. Renewable: yes (generator, §fluid rules).

### Physical / registry values
| Property | Value | Source |
|---|---|---|
| Hardness | **2.0** | blocks.json + Wiki |
| Blast resistance | **6.0** | blocks.json `resistance` + Wiki |
| Material / mineable tag | `mineable/pickaxe` | blocks.json |
| Correct tool | **any pickaxe, wooden or better** (wooden, copper, stone, golden, iron, diamond, netherite — harvestTools item ids 914/919/924/929/934/939/944) | blocks.json + items.json |
| Requires correct tool for drop | **Yes** — mined without a pickaxe: drops **nothing**, and takes the incorrect-tool time | Wiki |
| Drop (correct tool) | itself, 1× cobblestone (item id 35) | blocks.json `drops:[35]` |
| Transparent | No; filterLight **15** (fully opaque), emitLight **0** | blocks.json |
| Collision / shape | full 1×1×1 cube (collision shape id 1, same as stone) | blockCollisionShapes.json |
| Flammable / catches fire from lava | No / No | Wiki |
| Map color | **11 STONE**, rgb(112,112,112) | Wiki |
| Note-block instrument (block below) | **Bass Drum** | Wiki |
| Friction | default **0.6** (not in ice/slime family) | Wiki default |
| Piston push reaction | **Normal** (pushable and pullable, counts toward 12-block limit) | Wiki family rule |
| Redstone | opaque full cube = **solid conductor**: can be strongly/weakly powered, relays to adjacent components, supports wire/torch/lever on top, dust on top connects | Wiki redstone rules |
| Mob spawning | valid spawn surface (opaque full-cube top); no spawn-proofing | Wiki spawning rules |
| Sounds | stone sound group (break/place/step/hit/fall = stone set) | Wiki |
| Gravity / random tick / support need | none / none / none (self-supporting, floats) | — |
| Silverfish | can enter/hide → becomes `infested_cobblestone` (hardness 1.0, resistance 0.75, drops nothing; silk-touch mining it drops cobblestone) | Wiki + blocks.json |

### Mining times (Java, unenchanted, on ground, in air)
Default/hand (incorrect, no drop) **10.05 s**; wooden **1.5**; stone **0.75**; copper **0.6**;
iron **0.5**; diamond **0.4**; netherite **0.35**; golden **0.25** s.
Formula check: hardness 2 → correct-tool time = 2×1.5/speed (wood speed 2 → 1.5 s ✓);
incorrect = 2×5 = 10 s (+tick rounding 10.05) ✓.

### Obtaining
1. **Mining stone** with any pickaxe **without Silk Touch** drops cobblestone (silk touch → stone).
   This is the primary survival source — cobblestone is stone's drop, not usually mined directly.
2. Mining cobblestone itself with a pickaxe → itself.
3. **Generator**: flowing lava + water (exact rules below) — renewable.
4. Stonecutter: 1 stone → **2 cobblestone** (cutting recipe, Wiki).
5. Structures (note only): monster rooms (dungeons), jungle pyramids, pillager outposts,
   ocean ruins, strongholds, villages, woodland mansions, trail ruins, trial chambers
   (around baby-zombie spawners, with mossy), abandoned camps; superflat void platform
   single block at (8,-61,8).

### Fluid interaction — the exact rules (Wiki, Fluid page, verbatim semantics)
> 1. If **flowing lava contacts** a water block (source or flowing) in any direction
>    **except downward**, **the lava** turns into **cobblestone** (the lava's own cell).
> 2. If **lava flows into** a water block (source or flowing), **the water** turns into
>    **stone**. Due to rule 1 this can only happen from above.
> 3. If water (source or flowing) **contacts a lava source** on the **top or sides**,
>    the lava source turns into **obsidian**.
> 4. (Basalt: lava + soul soil below + blue ice adjacent — out of scope here.)

Consequences that matter for a generator:
- Cobblestone forms **in the flowing-lava cell**, adjacent to the water; the water cell
  survives. Mining the cobble re-opens the contact and the next lava flow re-forms it.
- Water touching the lava **source** destroys the source → obsidian. Generator geometry
  exists precisely to keep water off the source.
- Lava source **above** water: rule 3 does not apply (contact from below is not top/side);
  the lava flows down into the water → rule 2 → **stone** in the water cell.
- Flowing lava **above** water: downward contact is excluded from rule 1; it flows down
  into the water → **stone**. Flowing lava with water **above** it: top contact → rule 1 →
  **cobblestone** in the lava cell.
- A lava source never "flows horizontally as a source": it emits flowing lava into the
  neighbouring cell, and that flowing cell is what rule 1 converts.

### Uses / recipes (note; systems mostly not built yet)
- Smelting: cobblestone + any fuel → **stone**, 0.1 XP, 10 s (200 ticks).
- Crafting ingredient (often interchangeable with mossy/blackstone/cobbled-deepslate variants):
  furnace (8), dispenser, dropper, lever (stick+cobble), brewing stand, stone tools/weapons
  (3 cobble + 2 sticks for pickaxe/axe), andesite (diorite+cobble → 2), diorite
  (cobble+quartz → 2), cobblestone slab (3 → 6), stairs (6 → 4), wall (6 → 6),
  mossy cobblestone (cobble + vines **or** moss block → 1), armor-trim duplication, disc press.
- Anvil repair material for stone-tier tools.

### Family (separate blocks, own analyses later; values from 26.1 data)
All hardness 2.0 / resistance 6.0 / pickaxe / map color STONE unless noted:
`mossy_cobblestone` (1 state), `cobblestone_slab` (type top/bottom/double × waterlogged = 6 states),
`mossy_cobblestone_slab` (6), `cobblestone_stairs` (facing×half×shape×waterlogged = 80 states),
`mossy_cobblestone_stairs` (80), `cobblestone_wall` (4 sides none/low/tall × up × waterlogged = 324 states),
`mossy_cobblestone_wall` (324), `infested_cobblestone` (hardness 1.0, resistance 0.75, no drop).
Slab/stairs/wall are transparent to light (filterLight 0) despite opaque texture.

## 2. ZaCraftntion today

Exists and correct:
- Registry: `builtin::COBBLESTONE = 7`, `opaque_cube("zc:cobblestone", 2.0, ToolTag::Pickaxe)`
  (`crates/zc-registry/src/builtin.rs:27,368`) — hardness, tool tag, opacity 15, emission 0,
  full-cube shape/collision all match. Basics audit row: `match`
  (`docs/blocks/basics-audit-table.md:12`) for the fields we have.
- Meshing: tile 8 on **all six faces** (`crates/zc-meshing/src/tiles.rs:28,108`) — matches MC
  (same texture every face). Faithful textures assigned in both packs:
  `crates/zc-render/assets/packs/faithful-32x/tiles/cobblestone.png` (962 B) and
  `faithful-64x/tiles/cobblestone.png` (2,346 B), native-resolution atlas, user-selectable.
- Redstone: `is_redstone_conductor` (`crates/zc-behavior/src/redstone.rs:47`) — full cube +
  collision + opaque ⇒ cobblestone conducts, supports wire. Matches.
- Piston: pushable via hardness ∈ [0,50) proxy (`crates/zc-behavior/src/piston.rs:98`) —
  correct outcome for cobble (Normal), wrong mechanism (see gaps).
- Mob spawn support: collision + non-fluid check (`crates/zc-entities/src/store.rs:768`) —
  cobble is a valid surface. Matches.
- Fluid solidification produces cobblestone in the common generator case and is heavily
  tested (`crates/zc-behavior/src/fluid.rs:286-318`, tests `behavior_tests.rs:394,1152,1636`).
  **But two deviations, §3 G1/G2.**
- Placeable/give-able by key `zc:cobblestone`; save/replay persist it as state 7.

Missing / differs:
- **No blast resistance field**: TNT destroys by hardness proxy `[0,50)`
  (`crates/zc-behavior/src/tnt.rs:89-99`). Cobble (hardness 2) is destroyed by any TNT in
  range regardless of distance falloff — MC resistance 6 means it survives weak/distant
  blasts (e.g. ghast fireball immunity is exactly this). Phase 0 field, not cobble-specific.
- **No mining time / tool enforcement / drops**: creative instant-break only
  (`crates/zc-sim/src/interaction.rs:25-52`); hardness used only as breakable-or-not.
  No pickaxe requirement, no drop item, **stone does not drop cobblestone** — the main
  survival acquisition loop does not exist. No ItemDrop entity in use, no inventory items.
- **No smelting/crafting/stonecutter**: cobble→stone smelt, slab/stairs/wall/mossy recipes absent.
- **Terrain never places cobblestone** (no structures/dungeons yet; grep: zero hits in
  `zc-terrain`). MC natural occurrence is structure-only, so this is a structures gap,
  not a terrain-palette gap.
- **Family blocks absent**: mossy, slab, stairs, wall, infested — none registered.
- No map color, sound group, friction, flammability, push-reaction, note-block instrument
  fields on `BlockDef` (Phase 0 schema, `docs/blocks/PHASE0-FOUNDATION.md`). Cobble's values
  are all defaults, so nothing observable differs today except blast/mining/drops.
- No silverfish/infested mechanic (no silverfish entity).

## 3. Gap table

| # | Gap | Severity | Owner crate |
|---|---|---|---|
| G1 | **Fluid cell identity**: flowing lava flowing horizontally into water converts the **water cell** to cobble (`fluid.rs:275` `try_flow_into_target`); MC rule 1 converts the **lava cell**, water survives. Generator geometry/economy differs by one cell and consumes the water cell. | **High** (observable, generator builds break) | zc-behavior |
| G2 | **Source lava horizontally into water → obsidian** (`fluid.rs:309-311`, locked in by test `behavior_tests.rs:1163-1167`); MC: source emits flowing lava, that cell + water contact → **cobblestone**, source survives. Obsidian only when water contacts the source itself (rule 3). Our rule destroys lava sources MC keeps. | **High** | zc-behavior |
| G3 | No drops/mining: stone ↛ cobblestone, cobble mined by hand drops nothing rule absent, no mining times per pickaxe tier, no item entity/inventory. | **High** (survival loop) but system-wide | zc-sim + zc-entities + Phase 0 schema |
| G4 | Blast resistance 6 not modelled; TNT hardness proxy over-destroys cobble at range. | Medium | zc-registry schema + zc-behavior |
| G5 | Family absent: mossy (1 state), slab (6), stairs (80), wall (324), infested (1). | Medium (building palette) | registry+meshing shapes wave |
| G6 | Smelting cobble→stone + crafting/stonecutter recipes absent. | Medium (systems not built) | future furnace/crafting engines |
| G7 | Structure generation never places cobble (dungeons etc.). | Low now | future zc-structures |
| G8 | Schema fields absent (map_color 11, sound stone, friction 0.6, flammability 0, push Normal, instrument Bass Drum) — all defaults, no observable diff today. | Low | Phase 0 schema |
| G9 | Silverfish infestation absent. | Low | zc-entities future |

Note on G1/G2 verification: our exhaustive matrix test asserts the *resulting solid kind*
at the *target* cell; it does not assert which cell converted or that the other fluid
survives — which is how both deviations passed. The owner-correction test
(`behavior_tests.rs:1636`) encodes the same model. Fixing G1/G2 means rewriting those
expectations, with the Wiki rules above as the spec.

## 4. Parity plan (dependency-ordered)

1. **Fluid contact semantics** (zc-behavior only; no schema change).
   Rework `fluid.rs` interaction from "incoming fluid converts target cell" to MC's
   contact model: when a flowing-lava cell is adjacent to water in any direction except
   water-below-lava, convert the **lava cell** to cobblestone; water adjacent to a lava
   source on top/side converts the **source cell** to obsidian; lava flowing **down into**
   water converts the **water cell** to stone. Delete the `incoming_is_source → OBSIDIAN`
   horizontal branch. Keep delays/levels as-is.
   Tests (exact assertions): (a) flowing lava at (8,1,8), water source at (9,1,8) → after
   lava step, (8,1,8)=COBBLESTONE and (9,1,8) still WATER; (b) lava source (8,1,8), water
   (10,1,8), air (9,1,8) → cobble forms at (9,1,8), source at (8,1,8) still LAVA;
   (c) water flowing into lava source cell adjacency → source cell OBSIDIAN;
   (d) lava above water → water cell STONE, lava cell unchanged until it flows;
   (e) water above flowing lava → lava cell COBBLESTONE; (f) classic 5-trench generator
   forms cobble at the meeting cell and re-forms after mining, water+lava sources intact
   after 3 cycles. Rewrite matrix test to assert both cells.
2. **Phase 0 schema row** (zc-registry): cobblestone gets blast_resistance 6.0,
   tool_tier Wood, requires_correct_tool true, drops=cobblestone item, flammability (0,0),
   friction 0.6, push Normal, sound Stone, map_color 11, random_tick false, gravity false,
   support None, family Cube, state_props []. No new state ids (id 7 unchanged).
   Validator test asserts the row equals the 26.1 values above.
3. **Blast model** (zc-behavior tnt): replace hardness proxy with resistance-based
   falloff; test: cobble at TNT radius edge survives where dirt (resistance 0.5) does not;
   cobble adjacent to primed TNT is destroyed (resistance 6 < point-blank power).
4. **Mining + drops** (zc-sim mining engine + zc-entities ItemDrop; system-wide, cobble is
   a test case): survival break progress from hardness/tool speed; hand-mining cobble
   10.05 s no drop; wooden pickaxe 1.5 s drop 1 cobble; **stone mined without silk touch
   drops cobble**, with silk touch drops stone. Tests assert tick counts (30 ticks wooden,
   201 ticks hand) and drop item kind/count.
5. **Family wave** (building-shapes wave, append-only ids after current 124):
   mossy_cobblestone (1 state, Faithful mossy tile 32/64), cobblestone_slab (6 states:
   type×waterlogged — needs waterlogged support or documented deferral),
   cobblestone_stairs (80), cobblestone_wall (324) — wall/stairs need connection-shape
   meshing + placement update rules (own family engine, not cobble code).
   Infested_cobblestone only with silverfish.
6. **Recipes** when furnace/crafting/stonecutter engines land: smelt cobble→stone
   (200 ticks, 0.1 XP), stonecut stone→2 cobble, slab/stairs/wall/mossy/furnace/lever/
   stone-tool recipes as data rows.
7. **Textures**: already assigned (Faithful 32+64, all faces, no tint). Family tiles to
   assign from same packs when family lands (mossy_cobblestone, slab/stairs/wall reuse
   cobblestone tile in MC models). No action now.

## 5. Architecture blockers

- **B1 (real, small): fluid interaction is modelled as flow-into-target conversion.**
  MC's rules are contact-based with per-rule cell identity. Our `interaction_result`
  signature `(incoming_kind, incoming_is_source, target_state, is_downward) -> solid`
  cannot express "convert my own cell" or "convert the source I touched".
  Alternatives: (a) patch branches inside `try_flow_into_target`/`try_flow_down` —
  keeps wrong model, G1 cell identity still wrong when lava is already adjacent and
  water arrives second; (b) **recommended**: add a contact-check step in `step_fluid`
  before spreading — flowing lava checks 5 neighbours (not below) for water → self
  becomes cobble; water checks top/side neighbours for lava source → that cell obsidian;
  downward flow into opposite fluid keeps current target conversion (stone/obsidian/cobble
  by target kind). Cost: ~half day incl. test rewrite; contained in zc-behavior,
  registry+world deps only, no API change outside the crate.
- **B2 (systemic, already planned): BlockDef schema** lacks blast/tool-tier/drops/etc.
  Phase 0 design exists (`docs/blocks/PHASE0-FOUNDATION.md`); cobble needs no field
  beyond that list. Cost is the Phase 0 wave, shared by all blocks — do not special-case.
- **B3 (systemic): no item/inventory/mining-progress engine.** Cobble parity in survival
  is blocked on it, as is every block's drop. Own engine (zc-sim mining + entities
  ItemDrop), not per-block code.
- No blocker from state-id space (cobble = 1 state; family appends), meshing (full cube,
  tile exists), lighting (opacity 15), physics (full cube), save (id 7 stable).

## 6. Open questions for owner

1. Fluid fix timing: do G1/G2 now as a standalone zc-behavior fix (generator correctness,
   ~half day), or batch with the water/lava block analyses? Recommendation: now — it is
   the only place cobblestone itself behaves observably wrong today.
2. Family scope in the shapes wave: mossy+slab+stairs+wall together (324-state wall needs
   connection meshing), or mossy+slab first and wall/stairs with the general shapes engine?
3. Mining/drops: is survival mining progress + item drops the next system after Phase 0
   schema, or does creative instant-break stay until the survival loop is scheduled?
   (Cobble-from-stone is the first real survival resource loop either way.)

## Size estimate
Cobblestone itself: **S** — registry row already correct; texture done.
Parity debt is 1 contained behavior fix (G1+G2, ~half day with tests) + shared systems
(Phase 0 schema, blast model, mining/drops) + family wave (wall/stairs shape engine is
the only L item, shared across all materials).
