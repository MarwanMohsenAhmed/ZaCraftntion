# nether_wart_block — deep analysis and exact-parity plan

`minecraft:nether_wart_block` → ZaCraftntion `zc:nether_wart_block`,
state **695**, tile **236**. Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (identical row), Minecraft Wiki
`Nether Wart Block` / `Nether Wart` / `Warped Wart Block`.
Conflict order: official > structured dump > Wiki.

## 0. Verdict

The static cube is exact: single state, opaque full cube,
hardness/blast **1.0/1.0**, hoe-fastest with **no harvest gate**
(hand drops itself), opacity 15, emission 0, map colour
**28 COLOR_RED**, Faithful tile in both packs, stack-64 block
item, self-drop. What is missing is everything around it: the
**one-way recipe** (9 nether wart → 1 block, never reversible —
the defining trap of this block), the nether wart crop/item that
feeds it, composting at **85%**, crimson-forest generation, the
dedicated wart sound type (currently Grass), piglin-family spawn
prevention on top, and the warped wart sibling. It is
creative-only today.

## 1. Minecraft spec (exact)

- **States:** 1, no properties (dump-verified both versions;
  26.1 block 672, state 14846).
- **Hardness 1.0, blast 1.0**, `mineable/hoe`, no correct-tool
  requirement: hand break 1.5 s and drops itself; wooden hoe
  0.75 s, stone 0.4, iron 0.25, diamond 0.2 [verify copper tier
  timing against current dump — copper tools are newer than our
  tool set].
- **Map colour 28 COLOR_RED** (JE). Not flammable, does not catch
  fire from lava — despite looking like foliage, it is nether
  vegetation and fireproof, like crimson/warped wood.
- **Sound:** dedicated `block.nether_wart_block.*` type
  (dig.nether_wart), shared with warped wart block.
- **Crafting:** 9 nether wart (full 3×3) → 1 block.
  **Not reversible** — unlike hay bale/bone block/metal blocks,
  there is no unpack recipe; crafting it is a one-way sink for
  wart. Pin this negative: a generic 9↔1 storage-block sweep
  must never add the reverse.
- **Composting:** 85% chance to raise composter level by 1
  (both wart blocks). Note the wart item itself composts at 65%,
  so 9 loose warts beat 1 block — the block is a bad compost
  input by design.
- **Generation:** canopy of huge crimson fungi and scattered in
  crimson forests (ceiling and ground). Bone-mealing a crimson
  fungus on crimson nylium grows the huge fungus including wart
  blocks. No other natural source; the crop source is nether
  wart on soul sand in fortresses/bastions.
- **Spawn rule:** piglins, zombified piglins, and hoglins do not
  spawn on top of nether wart blocks (they can on warped).
  This is a per-mob spawn-prevention tag, not a general
  `spawn_surface = false`.
- **Push reaction:** normal (pistons push/pull it).
- **Negatives:** not a beacon base, not fuel, no instrument
  distinction recorded [verify note-block instrument — likely
  bass/harp default; do not invent], not a crop (planting wart
  on it does nothing; wart grows only on soul sand).
- **Sibling:** `warped_wart_block` — same 1.0/1.0 hoe cube,
  map 58 WARPED_WART_BLOCK, **not craftable at all** (only from
  huge warped fungi), compost 85%. The pair should land as one
  descriptor family with a `craftable` flag difference.

## 2. ZaCraftntion today

- `builtin.rs`: state 695 `opaque_cube("zc:nether_wart_block",
  1.0, ToolTag::Hoe)`; props arm blast 1.0, map 28,
  `SoundGroup::Grass`. No ignite/burn odds (correct: 0/0), no
  harvest gate (correct), default push/drop (correct self-drop).
- `tiles.rs`: tile 236 all faces; both Faithful packs carry it.
- `zc-items`: `block_item` row exists (stack 64). **No recipe**,
  and no `zc:nether_wart` item or crop block exists anywhere in
  the tree, so the recipe cannot resolve yet.
- No warped wart block, crimson/warped nylium/stem/fungus,
  composter, or Nether dimension/biome generation.
- Sound is Grass, not the dedicated wart type; `SoundGroup` has
  no wart variant yet.

## 3. Gap table

| Area | Minecraft | Ours | Severity |
|---|---|---|---|
| Static row | 1.0/1.0 hoe, map 28, opaque | exact | — |
| Recipe | 9 wart → 1, one-way | absent; wart item absent | H (survival identity) |
| Crop source | wart on soul sand, fortresses | absent (soul sand landed, crop not) | H |
| Sound | dedicated wart type | Grass | L |
| Composting | 85% | no composter / no field | M (shared) |
| Generation | crimson forest / huge fungus | no Nether gen | M (shared) |
| Spawn prevention | piglin family excluded on top | no such tag/mobs | L (shared) |
| Sibling | warped wart, uncraftable, map 58 | absent | M |
| Reverse recipe | **must not exist** | absent (correct, pin it) | — |

## 4. Plan (dependency order)

1. **XS data:** add `SoundGroup::NetherWart` (or `WartBlock`)
   shared by both wart blocks; pin tests for hardness/blast/
   map/no-gate hand drop.
2. **Wart crop wave:** `nether_wart` crop (age 0–3 on soul sand
   only, no light/water needs, mature loot 2–4 + Fortune) +
   `zc:nether_wart` item; then recipe 9 wart → block,
   `needs_table: true`, and an explicit test that no reverse
   recipe exists.
3. **Sibling:** `warped_wart_block` same descriptor row,
   map 58, no recipe; crimson/warped family descriptor so
   nylium/stem/fungus waves reuse it.
4. **Composter wave:** item-side `compost_chance` field;
   wart block 85, wart item 65.
5. **Nether generation wave:** crimson forest biome, huge
   fungus placer (bone-meal growth included), fortress wart
   gardens; piglin spawn-prevention tag when piglins land.

## 5. Owner questions

- `--` criteria: after recipe + crop + sound (recommended), or
  held for crimson generation?
- Land warped sibling in the same wave as the crop (recommended)
  or with the full crimson/warped wood family?
