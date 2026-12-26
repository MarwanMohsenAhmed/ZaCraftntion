# tuff — deep analysis

Status: landed concurrently in the working tree as state 811
(with polished_tuff 812, tuff_bricks 813) during this
analysis; not yet committed at analysis time. One state, no
properties. Dump-verified identical in 26.1 (block 984,
state 23452) and 1.21.11 (block 982, state 23250):
hardness 1.5, blast resistance 6.0, `mineable/pickaxe`,
filterLight 15, emitLight 0, stack 64, self-drop, full-cube
bounding box. Tuff is the deepslate layer's decorative stone
— its identity is generation depth plus the 1.21 building
family, not the cube row.

## What is exact today

- Registry row `opaque_cube("zc:tuff", 1.5, Pickaxe)` at
  state 811 (`crates/zc-registry/src/builtin.rs`), props arm
  blast 6.0, map colour 11 (STONE) `[verify]`, Stone sound.
- Faithful `tuff` tile in both 32x and 64x packs (verified in
  the sparse clones), block item row exists, stack 64,
  self-drop via the schema default.
- Non-flammable, not fuel, push reaction default (Normal),
  opaque conduction — matching vanilla negatives.
- Opaque-cube props guard covers the arm, so silent deletion
  would fail tests (wave-23 lesson).

## Gaps

1. **Harvest gate one tier too strict (bug).** The landed arm
   sets `ToolTier::Stone` + `requires_correct_tool`, but the
   dump `harvestTools` set is all seven pickaxes — wooden and
   golden pickaxes harvest tuff in vanilla, exactly like
   stone/cobblestone/blackstone (which correctly use
   `ToolTier::Wood`). Same error presumably on polished_tuff
   and tuff_bricks arms landed in the same batch. XS fix:
   tier Stone -> Wood on all three, with pin tests (zero tuff
   tests exist).
2. **No survival source.** Vanilla tuff generates only deep:
   large ore blobs below y=0 in every biome (up to ~864
   blocks, twice per chunk), as the filler around large iron
   ore veins (y -60..-8), and as trial-chamber building
   material. `zc-terrain` has no deepslate layer at all (ore
   placement replaces subterranean STONE only), no large
   veins, and no structures — so tuff is creative-only today.
   It must land with the deepslate stratification wave, not
   as an invented depth band in stone: tuff = "you are in
   the deepslate layer" is the identity, and scattering it
   through stone would invert that signal.
3. **Polishing recipes absent but landable now.** 4 tuff ->
   4 polished tuff (2x2, inventory-legal) and 4 polished
   tuff -> 4 tuff bricks; both targets and items already
   exist, so both recipes land today with
   `needs_table: false`. Chiseled tuff (2 polished slabs)
   and chiseled tuff bricks wait on slabs; the stonecutter
   ladder (1 tuff -> polished / bricks / chiseled / wall /
   stairs / 2 slabs at each tier) waits on the stonecutter.
   There is no recipe INTO raw tuff — pinned negative, do
   not invent one.
4. **Family shapes absent.** tuff/polished/brick slab,
   stairs, and wall (9 blocks) plus chiseled variants wait
   on connection-shape geometry (multi-box model system,
   shared with stairs/fence/pane) and slab merge placement.
   Slab hardness exception to pin when they land: stone-family
   slabs are 2.0, not the full block's 1.5 `[verify per
   material]`.
5. **Consumers deferred.** Trial chambers (the family's
   showcase structure, with copper), note-block instrument
   bass drum (no `instrument` field on `BlockProps` — shared
   note-block blocker; must not be derived from Stone sound,
   lapis counterexample), silverfish infested variant
   `[verify tuff is infestable]`, moss/vine replacement tags.
6. **Sound/map unverified.** Generic Stone sound vs vanilla
   tuff sound type `[verify decompiled]`; map colour 11
   assumed, needs a pin test naming the block.

## Plan (dependency order)

1. XS: tier Stone -> Wood on tuff/polished/bricks arms,
   4->4 polishing recipes, pin tests (props + recipe
   inventory-legality).
2. Deepslate stratification wave: tuff blobs below y=0 +
   large-iron-vein filler, with verified Java parameters,
   not an invented band.
3. Slab/stairs/wall family with the multi-box geometry wave;
   chiseled variants after slabs; stonecutter ladder with
   the stonecutter.
4. Trial chambers with structures; instrument field with
   the note-block wave.

## Owner questions

- `--` after the XS pass (gate + recipes + pins), or held
  until generation lands so the block is survival-obtainable?
  Recommended: held — a creative-only cube is not parity,
  same call as blackstone/purpur.
- Does the deepslate stratification wave jump the queue now
  that deepslate/tuff/calcite/amethyst rows are landing
  creative-only in a batch?
