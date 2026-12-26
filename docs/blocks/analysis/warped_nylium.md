# warped_nylium — deep analysis

Status: landed concurrently in the working tree as state
881, Faithful tiles 424 (top) / 425 (side), bottom reuses
the netherrack tile, block-item row present. Static cube
row is close, but two data bugs (no harvest gate, wrong
drop) and the whole identity — bone-meal spread,
vegetation sprouting, decay, huge-fungus substrate — are
absent. Today it is a creative-only teal cube that drops
itself by hand, which Minecraft never does.
Allocation to finish: 0 states / 0 tiles / 0 items for the
block itself.

Target baseline: local structured dump, Minecraft 26.1
cross-checked against 1.21.11 (identical for this block),
Wiki for behaviour.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- One block, one state, no properties. 26.1 block id 866,
  state 20957; 1.21.11 block id 864, state 20755.
- Full opaque cube: hardness 0.4, blast resistance 0.4,
  `filterLight` 15, `emitLight` 0, full-cube collision
  and face occlusion. Identical numbers to netherrack —
  nylium is a netherrack variant, not a dirt variant.
- Tool: `mineable/pickaxe`, **any-pickaxe harvest gate**
  (dump `harvestTools` lists all seven pickaxes incl.
  wooden/golden). Hand or wrong tool drops nothing.
- Drop: **netherrack ×1**, not itself. Itself only under
  Silk Touch. No XP; Fortune is a no-op. Stack 64.
- Map colour 58 WARPED_WART [verify against generator
  data; landed arm uses 58, same as warped wart block].
  Dedicated `nylium` sound type [verify]. Note-block
  instrument: bass drum [verify].
- Non-flammable, does not catch fire from lava (it is a
  Nether floor), not fuel, normal piston push
  (movable, sticky-pullable), redstone-conducting opaque
  cube, valid spawn surface, no gravity, not
  replaceable, friction 0.6. Random-ticking (decay,
  below). Enderman-holdable.
- Identity 1 — **bone-meal conversion**: bone meal used
  on netherrack with air above and any nylium adjacent
  (including diagonals [verify exact neighbourhood])
  converts that netherrack into the adjacent nylium type;
  both types adjacent → 50/50. Dispenser bone meal does
  the same. This is the renewable spread loop: one silk-
  touched block farms a whole floor.
- Identity 2 — **bone-meal sprouting**: bone meal used
  directly on warped nylium sprouts vegetation in a 5×5
  area centred on it, on nearby nylium/netherrack:
  mostly warped fungus, warped roots, nether sprouts,
  occasionally twisting vines (1–3 tall) and rarely the
  opposite (crimson) fungus. Exact per-cell weights
  [verify decompiled]; do not invent.
- Identity 3 — **decay**: random tick under an opaque
  block above (or snow cover) reverts it to netherrack,
  like grass/mycelium. No light threshold [verify] —
  unlike grass it is not light-driven, it is cover-
  driven.
- Identity 4 — **huge-fungus substrate**: bone meal on a
  warped fungus planted on warped nylium has a 40%
  chance per use to grow a huge warped fungus (stem,
  warped wart cap, shroomlights, twisting vines). On the
  wrong nylium the bone meal is not even consumed.
  Mushrooms also stay planted on nylium at any light
  level (mushroom-grow-block tag).
- Plant support: fungi, roots, sprouts and mushrooms
  plant on it; it is in the standard soil support set
  for Nether vegetation.
- No crafting recipe in either direction. Survival
  source: warped forest floor (silk touch to collect),
  bastion hoglin-stable chests (crimson is the listed
  one; warped [verify]), then bone-meal spread makes it
  renewable. Piglin bartering no longer offers it
  (removed in 1.16 development) — do not clone old
  barter tables.
- Negatives pinned: does not spread on its own by random
  tick (conversion is bone-meal only, unlike grass);
  does not convert soul sand/soil or basalt, only
  netherrack; warped fungus on crimson nylium never
  grows huge; not a beacon base; not compostable.

## Current behaviour in tree

- State 881 `opaque_cube("zc:warped_nylium", 0.4,
  ToolTag::Pickaxe)` in `crates/zc-registry/src/builtin.rs`;
  props arm sets blast 0.4, map 58, `SoundGroup::Stone`.
  Hardness/blast/opacity/emission all correct.
- **Bug 1 — no harvest gate**: the arm never sets
  `tool_tier`/`requires_correct_tool`, unlike the
  netherrack arm (Wood tier + gate). Breaking by hand
  currently pays a drop; Minecraft pays nothing.
- **Bug 2 — wrong drop**: default schema drop is itself;
  no loot arm pays netherrack. Mining it today yields
  warped nylium without Silk Touch, which short-circuits
  the whole silk/spread economy.
- Tiles correct: top 424, side 425, bottom netherrack,
  matching the Minecraft model; Faithful tiles present
  in both packs. Block item row present, stack 64.
- No behaviour references nylium anywhere:
  `grep nylium crates/zc-behavior crates/zc-sim
  crates/zc-terrain` is empty. No random tick (decay),
  no bone-meal handling (bone meal item exists but is
  inert — no use-on-block seam), no vegetation blocks
  to sprout (warped fungus/roots, nether sprouts,
  twisting vines all absent), no huge-fungus growth, no
  Nether dimension or warped forest generation.
- Sound is generic Stone vs dedicated nylium type;
  instrument unrepresentable (no `instrument` field);
  zero pin tests.

## Gap table

| Area | Minecraft | Ours | Severity |
|---|---|---|---|
| Static row | 0.4/0.4 opaque cube | exact | — |
| Harvest gate | any pickaxe | none (hand drops) | XS bug |
| Drop | netherrack, self only silk | itself always | XS bug |
| Bone-meal conversion | adjacent netherrack → nylium | absent (no use seam) | identity |
| Bone-meal sprouting | 5×5 warped vegetation | absent, vegetation absent | identity |
| Decay | covered → netherrack | no random tick | medium |
| Huge fungus | 40%/bone meal on match | absent | identity |
| Generation/source | warped forest, bastion | creative-only | high |
| Sound/instrument | dedicated / bass drum [verify] | Stone / no field | low |

## Plan (dependency-ordered)

1. XS data pass (zc-registry + zc-items): gate
   `ToolTier::Wood` + `requires_correct_tool`, drop
   `zc:netherrack` (silk path arrives with enchantments;
   until then self-drop is unobtainable, which is the
   honest state), pin tests mirroring netherrack's.
   Same pass for crimson_nylium (state 880, identical
   bugs) — one descriptor row each, never substring arms.
2. Decay arm in zc-behavior random tick: covered by
   opaque above → netherrack. Cheap; host (random-tick
   dispatch, caller-seeded RNG) already exists. Pin the
   no-light-threshold rule once verified.
3. Use-on-block seam (shared with moss spread, hoe,
   shears, door): bone meal on netherrack-adjacent-to-
   nylium conversion + bone meal on nylium sprouting.
   Sprouting needs the vegetation blocks first (warped
   fungus, warped roots, nether sprouts, twisting
   vines) — land those as cross/column plants, then the
   weighted 5×5 table with seeded acceptance tests.
4. Huge warped fungus growth (40% bone-meal roll,
   stem/wart/shroomlight/vine placer) — shares the tree-
   placer infrastructure; warped stem/hyphae blocks are
   prerequisites.
5. Nether dimension + warped forest generation, or a
   labelled creative-only interim; bastion loot with
   structures.
6. Dedicated sound group + `instrument` field when those
   shared fields land.

## Owner questions

- `--` criteria: recommended held until XS drop/gate
  pass + decay + bone-meal conversion/sprouting land;
  generation/huge-fungus as named deferrals, or full
  hold until the Nether exists?
- Land the XS pass now even though it makes the block
  survival-unobtainable until Silk Touch exists
  (recommended: yes, honest state), or keep self-drop
  as a labelled deviation?
