# packed_mud — deep analysis

Status: landed concurrently in the working tree as state 819
(with mud_bricks 820) during this analysis; not yet committed
at analysis time. One state, no properties. Dump-verified
identical in 26.1 (block 330, state 7758) and 1.21.11
(block 329, state 7557): hardness 1.0, blast resistance 3.0,
`mineable/pickaxe`, filterLight 15, emitLight 0, stack 64,
self-drop, full-cube bounding box. Packed mud is the mud
family's intermediate building block — its identity is the
crafting chain mud + wheat -> packed mud -> mud bricks, not
the cube row.

## What is exact today

- Registry row `opaque_cube("zc:packed_mud", 1.0, Pickaxe)`
  at state 819 (`crates/zc-registry/src/builtin.rs`), props
  arm blast 3.0. Pickaxe is the fastest tool, matching
  vanilla.
- Faithful `packed_mud` tile 346 in both 32x and 64x packs,
  byte-identical to the sparse-clone sources (verified with
  `cmp`), block item row exists, stack 64, self-drop via the
  schema default.
- Non-flammable, not fuel, push reaction default (Normal),
  opaque conduction — matching vanilla negatives.
- Both recipe ingredients already exist as items: `zc:mud`
  and `zc:wheat` (wheat is farmable via the landed crop).
- Opaque-cube props guard covers the arm, so silent deletion
  would fail tests (wave-23 lesson).

## Gaps

1. **Harvest gate invented (bug).** The landed arm sets
   `ToolTier::Wood` + `requires_correct_tool`, so bare hands
   and wrong tools break packed mud with no drop and at the
   slow 100-factor mining rate. Vanilla has no harvest gate:
   the dump carries no `harvestTools` set for packed mud
   (contrast mud_bricks, which lists all seven pickaxes),
   and the Wiki is explicit — "can be broken by hand, but
   using a pickaxe speeds up the process. It drops itself
   even when broken by hand." Pickaxe is speed-only here;
   the gate belongs to the mud-bricks sibling, and cloning
   it across was the error. XS fix: drop
   `requires_correct_tool` (keep `ToolTag::Pickaxe` for
   speed), pin test for hand-harvest.
2. **Map colour wrong.** Landed 26 (COLOR_BROWN); vanilla
   Java map colour is 10 DIRT. Same silent-error class as
   the wool/clay/glowstone colours. XS fix + pin. (Sibling
   note: mud_bricks landed 26 too; vanilla is 44
   TERRACOTTA_LIGHT_GRAY — fix in the same pass, and mud
   itself is 45 TERRACOTTA_CYAN vs landed 34 `[verify mud
   row separately]`.)
3. **Recipes absent but landable now.** Vanilla: 1 mud +
   1 wheat -> 1 packed mud, shapeless, inventory-legal
   (`needs_table: false`); then 4 packed mud in a 2x2 ->
   4 mud bricks, also inventory-legal. Both targets and all
   ingredients exist, yet no recipe mentions packed_mud or
   mud_bricks in `zc-items`, so the block is creative-only
   despite its whole purpose being craftable. No reverse
   recipe exists in vanilla — pinned negative, do not add
   unpacking to mud + wheat.
4. **Mud source still missing upstream.** Even with the
   recipe, survival packed mud needs survival mud: vanilla
   mud generates in mangrove swamps and trail ruins, and is
   made by using a water bottle on dirt/coarse/rooted dirt
   (dispenser-automatable). `zc-terrain` has no mangrove
   swamp biome and generates no mud; there is no water
   bottle item or use-on-block seam. Wheat is fine (crop
   landed), so mud is the chain's broken link.
5. **No natural generation.** Vanilla packed mud generates
   in trail ruins (with mud, mud bricks, and the mud-brick
   slab/stairs/wall family). No structures system exists
   yet; do not fake with terrain scatter — trail ruins are
   an archaeology structure, and packed mud in the wild
   should signal one.
6. **Family shapes absent.** mud_brick_slab (6 states),
   mud_brick_stairs (80), mud_brick_wall (324) wait on the
   multi-box/connection geometry wave and slab merge
   placement, like every slab/stairs/wall family. Their
   static rows are known: 1.5/3.0, any-pickaxe gate, map 44.
7. **Sound/instrument unrecorded.** Vanilla has a dedicated
   `packed_mud` sound type (`block.packed_mud.*`); landed
   arm uses generic Stone and `SoundGroup` has no PackedMud
   variant (Mud exists — do not reuse it, they are distinct
   types). Note-block instrument is harp (default), which
   must not be derived from the sound group when the
   `instrument` field lands (lapis counterexample); mud
   bricks are bass drum, so the family splits.

## Plan (dependency order)

1. XS: remove harvest gate, map colour 26 -> 10 (and
   mud_bricks 26 -> 44 in the same pass), both recipes
   with `needs_table: false`, pin tests (hand-harvest,
   props, recipe inventory-legality).
2. Mud source: mangrove swamp generation and/or water
   bottle use-on-block (shared use-on-block seam with axe
   strip/hoe till), so the chain is survival-reachable.
3. Mud-brick slab/stairs/wall with the multi-box geometry
   wave; stonecutter routes with the stonecutter.
4. Trail ruins with structures/archaeology; PackedMud
   sound variant + instrument field with the audio and
   note-block waves.

## Owner questions

- `--` after the XS pass (gate + map + recipes + pins), or
  held until mud itself is survival-obtainable? Recommended:
  held until the mud source lands — a recipe whose key
  ingredient is creative-only is not parity yet, same call
  as blackstone/tuff.
- Mud source priority: mangrove swamp biome generation vs
  water-bottle conversion first? The bottle route is smaller
  and also unblocks dispensers later; the biome is the
  vanilla bulk source.
