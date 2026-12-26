# shroomlight — deep analysis and exact-parity plan

Status: landed in the parent's uncommitted working tree during
analysis (state 829, tile 355); this file audits that row. No ids
claimed here beyond citing the landed ones.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Shroomlight" (accessed 2026-12-26), current code cited inline.

## 0. Verdict

Emission identity exact, three data bugs, survival source absent.
Correct: single state, hardness/blast 1.0/1.0, emission **15**,
opacity/filterLight 15, opaque full cube with collision,
self-drop with any tool or hand (no harvest gate), stack-64
block item, Faithful tile in both packs, and — unlike glowstone —
it correctly conducts redstone in our model because conduction
derives from full-cube + Opaque. Wrong: (1) tool is `Pickaxe`
because `emissive_cube` hardcodes it, Minecraft is **hoe-fastest**
(`mineable/hoe` in both dumps); (2) map colour landed 15,
Minecraft is **28 COLOR_RED**; (3) sound is generic `Grass`,
Minecraft has a dedicated `shroomlight` sound type. Everything
else missing is the source chain: no huge fungi, no nylium, no
crimson/warped fungus, no bone-meal growth, no Nether — so the
block is creative-only, and its renewable loop (bone meal on
fungus on matching nylium) cannot exist yet. Compost 65% and
harp instrument are unrepresentable today (no composter, no
`instrument` field).

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | 1 (no properties; dump 26.1 block 877, state 20976; 1.21.11 block 875, state 20774) |
| Hardness/blast | 1.0/1.0 |
| Tool | hoe fastest (`mineable/hoe`); **no harvest gate** — any tool or hand drops the block itself |
| Drops | itself, always; Silk/Fortune irrelevant |
| Emission | **15** (maximum), constant, works underwater |
| Light blocking | filterLight 15, not transparent |
| Map colour | **28 COLOR_RED** (not orange, despite the glow) |
| Sound | dedicated `shroomlight` sound type (`block.shroomlight.*`) |
| Instrument | default **harp** under a note block |
| Redstone | **conductor** — signals pass through it like a solid block; this is the explicit contrast with glowstone (transparent, non-conductor) |
| Composting | 65% chance to raise compost level by 1 |
| Crafting | none; no recipe in either direction |
| Generation | embedded near the top of huge crimson and huge warped fungi, natural and bone-meal-grown alike |
| Renewable | yes: crimson/warped fungus on matching nylium + bone meal grows a huge fungus carrying fresh shroomlights |
| Other physics | full cube, suffocates, mob spawn surface, piston-pushable, blocks beacon beam |

Negatives to pin: not flammable [verify against fire table —
wart-block siblings are non-flammable despite the organic look],
not fuel, not a beacon base, emits no redstone power itself
(conducts only), no crafting recipe must ever be invented for
it, piglin bartering gave shroomlight only in early 1.16
snapshots — do not add it to a bartering table without checking
the current loot table [verify].

## 2. Current ZaCraftntion

- `builtin.rs:659` `SHROOMLIGHT` = state 829 (uncommitted);
  def row `builtin.rs:2801`:
  `emissive_cube("zc:shroomlight", 1.0, 15)` — opacity 15,
  emission 15, occlusion ALL, Opaque, FullCube, collision,
  hardness 1.0, **tool Pickaxe** (hardcoded in `emissive_cube`,
  `builtin.rs:1736-1749`; crying obsidian shares the helper and
  genuinely is pickaxe, shroomlight is not).
- Props arm `builtin.rs:3724`: blast 1.0, **map_color 15**,
  sound **Grass**, no gate, self-drop by default. Blast, gate
  and drop are right; map and sound are wrong.
- Tile 355 (`zc-meshing/src/tiles.rs:742`), all faces
  (`tiles.rs:1317`); Faithful `shroomlight.png` present in both
  sparse clones and copied into both bundled packs.
- Item row `zc-items/src/lib.rs:634` `block_item(...)`, stack 64,
  no fuel — correct.
- Redstone: `is_redstone_conductor`
  (`zc-behavior/src/redstone.rs:49`) derives from full cube +
  Opaque, so shroomlight conducts — accidentally exact, and the
  mirror image of the glowstone bug (glowstone conducts here but
  must not; shroomlight must and does). Any future explicit
  `redstone_conductor` flag must set glowstone false and
  shroomlight true; a blanket "light blocks don't conduct" rule
  would break this block.
- Absent entirely: huge fungus generation/growth, nylium,
  crimson/warped fungus items/blocks, bone-meal use, composter,
  `instrument` field, dedicated sound group, Nether dimension.
  Zero tests name shroomlight.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Tool Pickaxe vs hoe-fastest (helper hardcodes it) | M — wrong mining speed class, visible in Survival | XS: parametrise `emissive_cube` tool or add hoe variant |
| 2 | Map colour 15 vs 28 COLOR_RED | S | XS |
| 3 | Sound Grass vs dedicated shroomlight type | S | XS data, needs `SoundGroup::Shroomlight` variant |
| 4 | No survival source: huge fungi + nylium + fungus + bone meal + Nether all absent | H — creative-only | L, shared fungus/Nether wave |
| 5 | Compost 65% unrepresentable (no composter/item field) | S | shared composter wave |
| 6 | Instrument harp unrepresentable (no field) | S | shared note-block wave |
| 7 | Conductor correctness is derived, not pinned; explicit-flag refactor could regress it | M | pin test now |
| 8 | Flammability row unset [verify]; bartering negative unpinned | S | verify + pin |

## 4. Plan (dependency order)

1. **XS data pass** (`zc-registry`): tool Hoe, map 28, sound
   group variant; pin tests for emission 15, hoe speed class,
   hand-drop, map, and redstone conduction through shroomlight
   (lever → shroomlight → lamp/wire) so the glowstone conductor
   fix cannot regress it.
2. **Fungus family wave** (shared): nylium pair, crimson/warped
   fungus, huge-fungus placer (stem + wart canopy + shroomlight
   placement near top, counts/positions from Mojang configured
   features, not invented), bone-meal use-on-block seam.
   Shroomlight count per fungus is a feature parameter — record
   from data, do not hardcode a guessed 3–6.
3. **Nether generation**: crimson/warped forest biomes place
   huge fungi; no fake overworld scatter before that.
4. **Consumers**: composter 65% row when the composter lands;
   `instrument = harp` when the field lands (explicit value,
   never derived from sound group — lapis/glowstone lesson).

## 5. Owner questions

- `--` criteria: recommended held until the XS pass plus a
  survival source (huge fungus loop) land; the cube alone is an
  unobtainable lamp. If creative-only parity is acceptable for
  Nether blocks until the dimension exists, say so once for the
  whole class (glowstone/netherrack/quartz share the question).
- Huge-fungus wave timing vs Nether dimension: fungus growth is
  testable in the overworld via bone meal once nylium exists;
  natural generation is not.
