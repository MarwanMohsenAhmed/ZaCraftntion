# Wave 20 report — sandstone family, note block

Registry 599 -> 604, tiles 136 -> 142. Studied 100 -> 105.

- sandstone/chiseled/cut (599-601): 0.8 pickaxe, map 2, top/
  side/bottom Faithful tiles, 4 sand -> sandstone, 4 sandstone
  -> 4 cut. Chiseled recipe needs sandstone slabs (absent),
  stonecutter deferred.
- smooth_sandstone (602, pulled forward): 2.0/6.0, smelting
  source deferred (no furnace).
- note_block (603): 0.8 axe, recipe 8 planks + redstone.
  Instrument/pitch/audio deferred (no audio system, no
  instrument field in props yet).
- Lapis ore items added (silk/give target), lapis block map
  corrected 27 -> 32 LAPIS, wet sponge distinct sound type.
- Sponge absorption spec pinned (BFS depth 6, cap 65 [verify
  constants]) but not implemented: needs immediate-update seam
  in edit path, not a scheduled tick. Recorded, not faked.

Verified fmt/clippy -D warnings/full tests.
