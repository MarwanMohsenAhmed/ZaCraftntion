# mud_bricks — deep analysis

## Headline

The cube row landed concurrently (state 820, tile 347, stack-64 item) and
its core numbers are right, but the survival chain that defines it is
missing and two data values are wrong: map colour is 26 in tree vs
Minecraft **44 TERRACOTTA_LIGHT_GRAY**, and neither crafting step exists
(mud + wheat → packed mud; 4 packed mud → 4 mud bricks), so the block is
creative-only despite mud and wheat both existing. Its sibling packed mud
(819) also carries a harvest gate Minecraft does not have.

## Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki for semantics)

- Single state, no properties. Hardness 1.5, blast resistance 3.0,
  opaque (`filterLight` 15), emission 0, stack 64, self-drop.
- Mining: pickaxe-efficient **with harvest gate** — all seven pickaxes
  (wooden through netherite incl. copper/gold) harvest; hand or wrong
  tool breaks with no drop. Wooden pickaxe 1.15 s (23 ticks).
- Map colour **44 TERRACOTTA_LIGHT_GRAY**; note-block instrument
  **bass drum**; dedicated `mud_bricks` sound type.
- Crafting chain, both steps inventory-legal (2×2, `needs_table: false`):
  1 mud + 1 wheat (shapeless) → 1 packed mud; 4 packed mud (2×2) →
  4 mud bricks. Wheat is the real cost: 1 wheat per brick.
- Packed mud itself: hardness 1.0 / blast 3.0, pickaxe-fastest but
  **no harvest gate** (drops itself by hand), map colour **10 DIRT**,
  harp instrument, dedicated `packed_mud` sound type.
- Mud source: mangrove swamp generation, or water bottle used on dirt /
  coarse dirt / rooted dirt (use-on-block + bottle remainder).
- Family: mud brick slab (6 states, hardness 1.5 — not the 2.0 slab
  exception), stairs (80 states), wall (324 states), all same
  1.5/3.0 pickaxe-gated row; stonecutter routes (1 brick → 2 slabs,
  1 → 1 stairs, 1 → 1 wall).
- Generation: trail ruins (packed mud + mud bricks); no natural
  overworld scatter beyond structures.
- Negatives: not flammable, not fuel, not beacon base, no smelting
  route, bricks never uncraft back to packed mud.

## Current behaviour in ZaCraftntion

- `zc:mud_bricks` state 820 (`crates/zc-registry/src/builtin.rs`):
  opaque cube, hardness 1.5, blast 3.0, `ToolTier::Wood` +
  `requires_correct_tool` (any-pickaxe gate — correct), Faithful tile
  347 in both packs, block item present. Map colour **26 (wrong, want
  44)**, sound generic `Stone` (want dedicated group).
- `zc:packed_mud` state 819: hardness 1.0, blast 3.0, tile 346, item
  present — but `requires_correct_tool = true` (wrong: hand must drop
  it) and map colour 26 (wrong, want 10).
- No recipes mention packed mud or mud bricks
  (`crates/zc-items/src/lib.rs`): the whole chain is absent even though
  `zc:mud` (313) and `zc:wheat` item both exist and wheat farming works.
- Mud itself is creative/give-only: no mangrove swamp biome, no water
  bottle item, no use-on-block seam.
- Slab/stairs/wall absent behind multi-box connection geometry;
  stonecutter absent; trail ruins absent (structures).
- No `instrument` field on `BlockProps` (bass drum unrecorded, shared
  note-block blocker). Zero tests name mud bricks or packed mud.

## Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row | 1.5/3.0, gate, opaque | exact | — |
| Map colour | 44 | 26 | XS data bug |
| Sound | dedicated `mud_bricks` | generic Stone | XS |
| Packed mud gate | none (hand drops) | gated | XS data bug |
| Packed mud map | 10 DIRT | 26 | XS data bug |
| Crafting chain | mud+wheat, 4→4, both 2×2 | absent | **identity** |
| Mud source | swamp / water bottle | none | survival source |
| Slab/stairs/wall | 6/80/324 states | absent | geometry wave |
| Stonecutter | 3 routes | absent | system |
| Generation | trail ruins | absent | structures |
| Instrument | bass drum | no field | shared |

## Plan (dependency order)

1. **XS data pass** (`zc-registry`): mud bricks map 44; packed mud map
   10 and drop its harvest gate; pin tests naming both blocks (gate,
   map, blast) so the silent-error class fails loudly.
2. **Recipes** (`zc-items`): packed mud = mud + wheat shapeless,
   `needs_table: false`; mud bricks = 4 packed mud → 4,
   `needs_table: false`. Both resolve today; this alone makes the
   chain survival-craftable wherever mud can be obtained.
3. **Mud source**: water bottle item + use-on-block seam (dirt/coarse/
   rooted dirt → mud, bottle remainder, splash sound) — shared seam
   with hoe/axe-strip/bone meal; mangrove swamp generation with the
   biome wave. Do not fake a crafting recipe for mud.
4. **Sound groups**: add `SoundGroup::MudBricks` / `PackedMud` (and
   `Mud`) variants when the audio wave defines dedicated groups; data
   assignment is one arm each.
5. **Family shapes** with the slab/stairs/wall geometry wave: slab
   hardness 1.5 pin (not 2.0), wall connection solver, stonecutter
   rows in the same wave.
6. **Trail ruins** with structures; instrument field with note block.

## Owner questions

- `--` criteria: recommended after XS pass + both recipes land (cube +
  chain complete); held only if family shapes are required for `--`.
- Water-bottle mud creation vs waiting for mangrove swamp: bottle route
  is the renewable survival source and needs the use-on-block seam
  anyway; recommend it rides that seam's first wave.
