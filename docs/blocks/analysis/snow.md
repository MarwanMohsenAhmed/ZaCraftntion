# snow — deep analysis

## Headline

Absent entirely. `snow` is the stackable ground-cover layer (8 states,
`layers` 1–8), not the full cube: `snow_block` (state 822) and
`powder_snow` (825) landed, but the layer family that snowfall, snow
golems, and the snowy grass/podzol states all exist for does not.
Allocation is cheap — **8 states / 1 item / 0 new tiles** (Faithful
`snow.png` already bundled as tile 41 for snowy grass and snow_block,
verified in f32+f64 clones) — but two shape facts break current
infrastructure assumptions: outline height is `layers × 2/16` while
collision height is `(layers − 1) × 2/16` (one layer has **no**
collision, eight layers collide at 14/16, never a full cube), and
`zc-physics` serves collision and raycast targeting from one shared
`non_full_shape` table, so snow cannot be expressed until those split.

## Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics, Java)

| Property | Value |
|---|---|
| Block id (26.1 / 1.21.11) | 276 / 275, states 6919–6926 / 6718–6725, `layers` 1–8, default 1 |
| Hardness / blast | 0.1 / 0.1 |
| Tool | shovel, **required for any drop**; hand/other tool breaks it, drops nothing (even Silk Touch on a non-shovel) |
| Drop (non-Silk shovel) | 1 snowball **per layer** (8 layers = 8 snowballs); explosions likewise |
| Drop (Silk Touch shovel) | 1 snow-layer item per layer, except 8 layers → 1 **snow block** |
| Map colour | 8 SNOW |
| Light | emission 0, `filterLight` 0 — transparent to light at every thickness (clone trap: snow_block is 15) |
| Stack | 64 (item id 338 in 26.1); snowball item stacks 16 |
| Sound | dedicated snow type |
| Outline height | `layers × 2/16` (2/16 … 16/16) |
| Collision height | `(layers − 1) × 2/16` (0 … 14/16) — you sink one layer into it; jump clears 1 block + 3 layers |
| Support | full top face below, minus `snow_layer_cannot_survive_on` (ice, farmland…), plus `snow_layer_can_survive_on` exceptions `[verify tag contents]`; support removed → breaks, **no drop** (Java; Bedrock gravity fall is not our target) |
| Stacking | placing snow onto existing snow increments `layers` (to 8) instead of placing beside/above |
| Replaceable | exactly 1 layer is replaceable by block placement (like short grass); ≥2 layers are not |
| Recipe | 3 snow blocks (row) → 6 snow layers, table; layer item is not itself an ingredient |
| Melt | random tick: block light ≥ 12 at its position melts **all layers at once**, no drop (Java; gradual melt is Bedrock). Daylight does not melt it; warm-biome melt is Bedrock-only — negatives pinned |
| Snowfall | weather accumulation on solid full top faces (not ice/packed ice), block light ≤ 9, sky access, cold biome/altitude; `snowAccumulationHeight` gamerule default 1 (0 = none, ≥8 = full piles) |
| Generation | single layers over snowy/cold biomes by elevation snow-line; village piles multi-layer; ancient cities |
| Cover derivation | 1 layer on grass/podzol/mycelium flips it to its snowy variant; >1 layer makes grass decay to dirt on random tick; snow on nylium reverts it to netherrack |
| Breaks, no drop | water/lava flows in, piston extends/moves a block in, support removed |
| Flammability | non-flammable, does not catch from lava — negatives pinned |

Family context: snow golem trail lays 1 layer per step in cold/medium
biomes; falling gravity blocks replace a snow layer on landing but do
not fall through snow covering the block below them.

## Current ZaCraftntion behaviour

- **No `zc:snow` state, item, or recipe anywhere.** Only relatives:
  `snow_block` 822 (0.2/0.2, map 8, `SoundGroup::Snow`, drop key
  `zc:snowball`), `powder_snow` 825, snowy grass 124, snowy podzol 173.
- **`zc:snowball` item does not exist** (see snow_block.md): the schema
  drop key dangles and mining snow_block pays nothing. Snow's per-layer
  loot hits the same wall — the snowball row is a shared prerequisite.
- Snowy grass/podzol are orphaned states: nothing derives them (no
  neighbour check sets `snowy=true`), and mycelium (679) has no snowy
  variant at all. Grass random tick (`crates/zc-behavior/src/grass.rs`)
  treats snowy grass as grass but knows nothing of cover thickness, so
  the >1-layer decay-to-dirt rule is inexpressible today.
- Geometry precedent exists but is single-height: carpet 776–791 is
  `NonFull` 1/16 in both duplicated extents tables
  (`zc-meshing` `non_full_extents`, `zc-physics` `non_full_shape`),
  farmland 15/16 likewise. Snow needs 8 heights × 2 tables, and —
  the real gap — physics uses the **same** `non_full_shape` for
  `collision_shape` and `targeting_shape`, while snow's collision is
  one layer shorter than its outline. Landing snow on the shared table
  either makes 1 layer solid (wrong: blocks walking/step-assist) or
  makes the top 2/16 un-targetable.
- Placement (`zc-sim` `try_place`) is one-cell, schema-`replaceable`
  only, and refuses `existing == place_id` outright — so
  increment-on-stack is inexpressible, and 1-layer-replaceable vs
  ≥2-not needs a state-dependent replaceable check, not the static
  props flag. Support-gate precedents exist (sapling/wheat refusal).
- Support pop: ground-plant pop machinery exists in behaviour
  (`step_ground_plant`, schedule-only neighbour updates, delay-1), but
  no full-top-face/sturdy-face predicate; snow would need its own arm
  and would float for a tick after support removal (observable vs
  Java same-tick; shared immediate-seam question).
- Random-tick host + seeded RNG exist (grass/farmland/wheat arms), so
  the melt arm has a home; block-light query exists via world light
  nibbles. But there is **no weather, no biome temperature, no snowy
  biome** (`zc-terrain` biomes: Ocean/Plains/Forest/Desert/RockyHills),
  so snowfall accumulation and natural generation have no producer.
- No snow golem (construction pattern, entity, trail) — trail is a
  snow-layer consumer, not a prerequisite.
- Piston push reaction: snow is Destroy-class in Java (piston breaks
  it, no drop); `PushReaction::Destroy` exists and is used by plants.
- `spawn_surface` derivation (`has_collision && FullCube`) would
  correctly exclude NonFull snow; pin it anyway (mobs do not spawn on
  snow layers in Java `[verify]`).

## Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | 8 layer states + item + 3-block→6-layer recipe absent | H | S — append-only rows, tile 41 reuse |
| 2 | Collision ≠ outline height; physics shares one extents fn for collision+targeting | H | S — split tables / per-state height fn in both crates, keep in lockstep |
| 3 | `zc:snowball` item missing; per-layer loot + shovel gate unpayable | H | XS — shared with snow_block fix |
| 4 | Stacking placement (increment layers) + state-dependent replaceable (1 yes, ≥2 no) | H | S — `try_place` clicked-cell merge arm (slab-merge sibling) |
| 5 | Support rule (full top face, cannot-survive set) + pop-no-drop | M | S — sturdy-face predicate shared with carpet/candle/attachment families |
| 6 | Melt random tick (block light ≥ 12, all layers, no drop) | M | XS — behaviour arm on existing host |
| 7 | Snowy derivation grass/podzol (+ mycelium variant state), >1-layer grass decay, nylium revert | M | S — neighbour-edit arm; mycelium snowy = +1 state/tile check |
| 8 | Snowfall accumulation + snowy generation (weather, temperature, biomes, gamerule) | M | L — weather/biome system wave |
| 9 | Silk Touch layer/block drops | L | shared enchantment system |
| 10 | Snow golem trail consumer | L | with golem wave |

Negatives to pin before family sweeps: 8 layers is not a snow block
(collision 14/16, filterLight 0, non-Silk drop 8 snowballs not a
block); daylight/warm biome do not melt in Java; support loss and
fluid/piston intrusion drop nothing; powder snow is not a substitute
in the recipe or stacking; snow_block itself never melts.

## Dependency-ordered plan

1. **Snowball + loot honesty (zc-items/zc-registry):** snowball item
   (stack 16), snow_block ×4 loot arm + shovel gate — the shared XS
   from snow_block.md step 1, prerequisite for snow loot.
2. **Layer family rows + geometry split:** 8 `NonFull` states
   (0.1/0.1, shovel gate, map 8, Snow sound, opacity 0, Destroy push,
   `spawn_surface` false), item row, recipe; meshing extents
   `layers×2/16`, physics collision `(layers−1)×2/16` with targeting
   split from collision; pin tests for heights 1/2/8 in both crates.
3. **Placement semantics (zc-sim):** support gate, stack-increment
   merge, 1-layer replaceable; behaviour support-pop (no drop) and
   melt arm; snowy derivation + grass decay + nylium revert.
4. **Weather/biome wave:** temperature + snowfall accumulation
   (light ≤ 9, not ice/packed ice, `snowAccumulationHeight`) and
   snowy generation; do not fake with plains scatter.
5. **Consumers:** snow golem trail, Silk Touch drops with the
   enchantment system.

## Owner questions

- `--` after step 3 (family fully playable, weather deferred) vs held
  for snowfall/generation (recommended: held — identity is weather
  cover; a hand-placed layer alone is decoration).
- Physics extents split now as a snow-only arm, or fold into the
  multi-box model system timing (shared with carpet/candle/lever)?
- Weather queue position: snow is its first real customer, ahead of
  rain/waterlogging consumers — jump the queue or wait?
