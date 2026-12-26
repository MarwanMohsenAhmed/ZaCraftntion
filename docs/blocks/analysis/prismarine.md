# prismarine — deep analysis and exact-parity plan

Status: state 683 landed in wave 27, with `prismarine_bricks` 684
and `dark_prismarine` 685. Java target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Prismarine" (accessed 2026-12-26), Faithful reference texture and
`.mcmeta`, current code cited inline.

## 0. Verdict

The static cube is mostly right: one state, hardness 1.5, blast
resistance 6.0, opaque full cube, any-pickaxe harvest gate, self-drop,
stack-64 block item, stone sound, Faithful tile 218 in both packs.
Two concrete defects stand out:

1. **Map colour is wrong.** The shared prismarine-family props arm
   sets `map_color = 27`; plain prismarine is **23 COLOR_CYAN**.
   The same arm also forces bricks/dark prismarine to 27, so their
   rows need a separate audit instead of inheriting this value.
2. **The defining texture animation is absent.** Minecraft prismarine
   slowly interpolates through four texture frames. ZaCraftntion
   cropped the Faithful vertical strip to frame 0 because the atlas
   loader accepts only square tiles, so the block is permanently
   frozen in one colour phase.

Beyond that, the survival loop and consumers are missing: no
prismarine shard item or recipe, no guardians, no ocean monument or
cold-ocean-ruin generation, no conduit frame behaviour, and no
prismarine stairs/slab/wall derivatives or stonecutter.

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | 1, no properties; 26.1 block 527, state 12631; 1.21.11 block 525, state 12429 |
| Shape | Full cube, opaque, `filterLight=15`, emission 0 |
| Hardness / blast | 1.5 / 6.0 |
| Tool | Any pickaxe harvests; hand/wrong tool drops nothing |
| Drop | Itself; no Fortune/Silk distinction |
| Item | Stack 64, renewable |
| Map colour | **23 COLOR_CYAN** |
| Sound | Stone sound type |
| Note-block instrument | Bass drum |
| Flammability | Non-flammable; does not catch fire from lava |
| Crafting | 4 prismarine shards in a 2x2 square -> 1 prismarine (inventory-grid legal) |
| Natural generation | Main construction block of ocean monuments; also in cold ocean ruins |
| Renewal source | Prismarine shards drop from guardians and elder guardians |
| Conduit | Valid conduit frame/activation block, together with prismarine bricks, dark prismarine, and sea lanterns |
| Derivatives | 3 prismarine -> 6 slabs; 6 -> 4 stairs; 6 -> 6 walls; stonecutter: 1 -> 2 slabs, 1 stair, or 1 wall |
| Other consumer | Tide armor-trim smithing-template duplication uses diamond + matching template + prismarine -> 2 templates |

Family context, recorded so the shared arm does not hide it:

- Prismarine bricks: 9 shards -> 1 block.
- Dark prismarine: 8 shards around 1 black dye in Java -> 1 block.
  Ink sac is the Bedrock/Education ingredient, not the Java recipe.
- All three full blocks share hardness 1.5, blast 6.0, one state,
  opaque cube, any-pickaxe gate, and stack 64 in both local dumps.
- Their stairs/slabs are separate blocks: each stair form has 80
  states and each slab form 6 states in the dumps. Plain prismarine
  also has a 324-state wall form. None of those derivatives exist in
  ZaCraftntion yet.

### Animated texture contract

Plain prismarine is not a static-texture block. Its cracks cycle
through light blue, green, purple, and dark blue. The Faithful
reference preserves Minecraft's animation metadata:

- Source image is a vertical strip of **4 square frames**:
  32x128 in Faithful 32x and 64x256 in Faithful 64x.
- `frametime = 300` ticks per listed frame.
- `interpolate = true`, so frames cross-fade rather than snapping.
- Frame sequence:
  `0, 1, 0, 2, 0, 3, 0, 1, 2, 1, 3, 1, 0, 2, 1, 2, 3, 2, 0, 3, 1, 3`.
- 22 listed frames x 300 ticks = 6,600 ticks = 5 minutes 30 seconds
  per full cycle.

This is client texture animation, not block-state or simulation
behaviour: every prismarine face shares the same global phase, and
replay/world state must not store an animation counter per block.

## 2. Current ZaCraftntion

- `crates/zc-registry/src/builtin.rs:355` allocates
  `PRISMARINE = 683`; bricks/dark follow at 684/685.
- `builtin.rs:2451` defines `zc:prismarine` as an opaque cube with
  hardness 1.5 and `ToolTag::Pickaxe`.
- The shared props arm at `builtin.rs:3126` sets blast 6.0, stone
  sound, wooden-tier requirement, and `requires_correct_tool=true`.
  That correctly makes every pickaxe harvest and hand/wrong tools
  drop nothing under the current tier model.
- The same arm sets `map_color = 27` for all three variants. For
  plain prismarine this contradicts the verified value 23. Because
  the arm is shared, fixing only the number without checking the
  other two variants would repeat the family-arm error class.
- `crates/zc-items/src/lib.rs:437` has a stack-64
  `block_item("zc:prismarine", PRISMARINE)`, so placement, creative
  inventory, `/give`, and self-drop have a target.
- `crates/zc-meshing/src/tiles.rs:456` allocates tile 218 and maps
  every face of state 683 to it. Bricks/dark use tiles 219/220.
- Both bundled Faithful packs contain `tiles/prismarine.png`, but
  they are cropped square first frames (32x32 / 64x64), not the
  upstream 4-frame strips. The resource-pack loader rejects
  non-square tiles, and neither meshing nor the shader has an
  animated-tile phase/interpolation path.
- No `zc:prismarine_shard` item, shard recipe, guardian/elder
  guardian, ocean monument, cold ocean ruin, conduit, sea lantern
  frame set, prismarine stairs/slab/wall, stonecutter, or smithing
  template system exists in the current tree.
- `BlockProps` has no note-block `instrument` field, so the bass-drum
  identity is unrecorded in data (shared note-block gap).
- No test names prismarine. The row's gate, map colour, tile, and
  item therefore have no pin against silent family-arm drift.

## 3. Gap table

| # | Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| 1 | Map colour | 23 COLOR_CYAN | 27 via shared family arm | Data bug |
| 2 | Texture | 4 frames, 300-tick interpolated 22-step cycle | Frozen frame 0 | Identity/visual |
| 3 | Crafting | 4 shards -> prismarine | No shard item or recipe | Survival loop |
| 4 | Source mobs | Guardian/elder guardian shard drops | No guardians | Survival loop |
| 5 | Generation | Ocean monuments + cold ocean ruins | No structures/ocean generation | Survival source |
| 6 | Conduit | Valid activation-frame block | No conduit or frame set | Consumer |
| 7 | Derivatives | Slab/stairs/wall + stonecutter cuts | Absent | Family completeness |
| 8 | Instrument | Bass drum | No instrument field | Shared data |
| 9 | Smithing | Tide template duplication ingredient | No smithing/templates | Deferred consumer |
| 10 | Tests | Row should be pinned | No prismarine-named tests | Regression risk |

## 4. Exact-parity plan (dependency order)

1. **XS data fix:** split or parameterise the prismarine-family props
   arm so plain prismarine gets map colour 23. Audit bricks and dark
   prismarine from authoritative data before assigning their values;
   do not assume all three share one colour. Add pin tests for state
   683 hardness/blast/gate/map/sound/tile/item stack.
2. **Shard item + recipes:** append `zc:prismarine_shard` as a stack-64
   material, then add 4 shards -> prismarine with
   `needs_table=false` (2x2). In the same family pass, 9 shards ->
   bricks and 8 shards + black dye -> dark prismarine, both
   table-sized. This makes the blocks craftable as soon as any shard
   source exists and prevents a recipe pointing at a missing item.
3. **Animated atlas support:** extend the pack format/loader to carry
   animation metadata instead of cropping strips. Preferred shape:
   store the 4 frames as atlas tiles (or an animation strip region),
   expose a global tick/time uniform to the shader, and interpolate
   between the current/next sequence frames using the exact
   22-entry sequence and 300-tick frametime. The same mechanism
   should serve sea lanterns, fluids, fire, and other animated
   tiles; do not special-case prismarine in the mesher. Decide tile
   accounting explicitly: 4 frame tiles consume atlas capacity,
   while a shader-side strip/region avoids pretending each frame is
   an unrelated block tile.
4. **Survival sources:** guardians/elder guardians with shard loot,
   then ocean-monument and cold-ocean-ruin structure generation.
   Monument generation must use the whole family correctly:
   plain prismarine and bricks in bulk, bricks in the supporting
   pillars, dark prismarine around the gold core, plus sea lanterns
   and elder guardians. Exact structure layout belongs to the
   structures wave; this analysis only pins prismarine's role.
5. **Conduit frame set:** when conduit lands, register prismarine,
   prismarine bricks, dark prismarine, and sea lanterns as the valid
   frame blocks. Pin the negative too: ordinary stone/decorative
   blocks do not activate a conduit merely by forming the shape.
6. **Derivatives:** prismarine slab/stairs/wall through the shared
   slab/stairs/wall geometry waves, with crafting and stonecutter
   recipes above. Reuse tile 218 and the animated-tile path so the
   derivatives animate with the full block.
7. **Shared fields:** add `instrument = BassDrum` when `BlockProps`
   gains the instrument field; add tide-template duplication only
   with the smithing system.

## 5. Owner questions

1. Animated tiles: spend 4 atlas tiles per animated texture, or add
   a separate animation-strip region/shader path before more animated
   blocks land? The strip path is cleaner but is renderer work.
2. Should `--` for prismarine wait for the animated texture plus
   shard recipe, with monument/conduit deferred as family systems?
   Recommended: yes; a frozen prismarine is visibly not parity.
3. Land shard recipes before guardians/monuments exist (creative
   shards only), or hold them for the ocean wave? Recommended: land
   the item/recipes early; they are cheap and unblock testing.

## 6. Uncertainties

- Bricks/dark-prismarine map colours were not verified in this pass;
  only plain prismarine's 23 COLOR_CYAN is asserted. The current
  shared 27 must not be treated as evidence for any of the three.
- Exact guardian shard drop counts/Looting behaviour and monument
  layout belong to their own mob/structure analyses; no numbers are
  invented here.
- Whether Faithful's four frames are pixel-identical in timing to
  vanilla is established by its `.mcmeta`; visual approval remains
  Marwan's in-game verdict once animation renders.
