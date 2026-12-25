# Wave 21 report — wool, cobweb, ground plants

Registry 604 -> 626, tiles 142 -> 164. Studied 105 -> 110.

- **16 wool colours** (604-619): 0.8, flammability 30/60, wool
  sound, dye map colours [verify list]. Dyeing/sheep deferred.
- **cobweb** (620): 4.0/4.0, cutout full shape no collision,
  drops string (sword/shears self-drop deferred), movement
  slowdown deferred to physics medium query.
- **short_grass/fern/dead_bush/bush/short_dry_grass** (621-625):
  cross plants, replaceable, push Destroy, foliage tint where
  Minecraft tints, seeds 12.5% grass/fern, dead bush sticks
  0-2, support pop scheduled (dead/dry also on sand).
- Sandstone harvest gate + 2x2 recipe table-gate fixed from
  wave-20 analyses; pack manifest substring bug (bush/blue_wool
  tiles silently unregistered) fixed, caught by pack test.

Deferred: beds (2-block occupied/facing system), dispenser
(block-entity container + immediate-update seam, analysis
complete), rails geometry, tall plants, seagrass.

Verified fmt/clippy -D warnings/full tests.
