# Wave 22 report — flowers and mushrooms

Registry 626 -> 643, tiles 164 -> 181. Studied 109 -> 114.

17 cross plants: dandelion, golden_dandelion, torchflower,
poppy, blue_orchid, allium, azure_bluet, four tulips,
oxeye_daisy, cornflower, wither_rose, lily_of_the_valley,
brown/red mushroom. Self-drop, replaceable, push Destroy,
support pop (mushrooms on opaque), dye map colours [verify].
Short grass/fern tint corrected to grass channel. Note block
map 13 + fuel 300 corrected. Cobweb map 3 + harvest gate.

Deferred: dye crafting, suspicious stew, bee flower data on
props, wither rose damage, mushroom spread/huge mushrooms,
bone meal, beds/rails/dispenser systems (analyses complete,
architecture blockers recorded: two-cell placement, atlas
overflow 181+114 tiles, block-entity store, immediate-update
seam shared by sponge/dispenser/note/bed).

Verified fmt/clippy -D warnings/full tests.
