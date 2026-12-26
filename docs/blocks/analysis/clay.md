# clay — deep analysis and exact-parity plan

`minecraft:clay` → ZaCraftntion `zc:clay`, state **672**, tile
**204**. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local
dumps, Minecraft Wiki `Clay`. Conflict order: official >
structured dump > Wiki.

## 0. Verdict

Static skeleton right, one data error, identity consumers absent:
0.6/0.6 shovel-fastest opaque cube, gravel sound, Faithful tile
both packs, stack-64 item, 4 clay balls loot, 4 balls → clay
recipe inventory-legal. But **map colour landed 19; Minecraft is
9 CLAY** — a dedicated map colour, not a dye colour. Around it:
no natural generation (river/lake disks, lush caves), no furnace
(clay → terracotta, ball → brick), no mud→clay dripstone
conversion, no Silk Touch self-drop, no note-block flute
instrument field, no azalea/propagule support predicate entry.

## 1. Minecraft spec

Dump-verified (26.1): block id **281**, single state **6946**,
hardness **0.6**, resistance **0.6**, filterLight 15, emitLight 0,
material `mineable/shovel`, **no harvestTools gate** (any item
harvests, shovel fastest), drops clay_ball item. 1.21.11 identical
apart from ids. Wiki: map colour **9 CLAY**, note-block
instrument **flute**, sound type `gravel`, not flammable, not
luminous, stack 64, renewable. Tags: `enderman_holdable`,
`lush_ground_replaceable`, `small_dripleaf_placeable`,
`mineable/shovel`. Azalea bushes and mangrove propagules can be
planted on clay; growing an azalea tree converts the clay below
to rooted dirt.

Loot: exactly **4 clay balls** with any tool; Silk Touch drops
the block itself; Fortune does not increase balls. Explosion
drop decay applies as usual. Crafting: 4 clay balls in 2×2 →
1 clay (inventory-legal). Smelting: clay block → terracotta
(0.35 XP), clay ball → brick (0.3 XP [verify]). Consumers:
bricks → bricks block/flower pot/decorated pot; terracotta →
16 dyed variants + glazed.

Generation: shallow-water crystal-shaped disks replacing dirt in
rivers/lakes/oceans in most grassy biomes; lush caves pond
floors in large quantities plus blobs (46 attempts/chunk, size
0–160, replacing stone/granite/diorite/andesite/tuff/deepslate);
village mason houses, taiga fisher cottages, abandoned camps;
trail ruins suspicious gravel loot 4.4%. Post-generation: mud
above a block with pointed dripstone hanging underneath converts
to clay with 45/256 ≈ 17.6% chance per random tick (mean
≈388 s), never in the Nether — the renewable clay farm.

## 2. Current ZaCraftntion behaviour

- `builtin.rs:331` state 672, `opaque_cube("zc:clay", 0.6,
  ToolTag::Shovel)` — correct shape/hardness/tool, no gate
  (correct: `requires_correct_tool` unset).
- Props arm `builtin.rs:2925`: blast 0.6 ✓, **map 19 ✗ (9)**,
  gravel sound ✓, drop clay_ball.
- Loot arm `zc-items:682`: exactly 4 balls ✓. Recipe 4 balls →
  clay, `needs_table: false` ✓. Items: block item + clay_ball
  material, both stack 64 ✓. Tile 204 Faithful 32/64 ✓.
- No generation: `zc-terrain` has no clay anywhere (grep empty),
  no lush caves biome, no underwater disks.
- No furnace/smelting, so terracotta (673) and brick item have
  no survival source through clay; brick recipe chain dead-ends.
- No mud→clay conversion: mud (313) exists, pointed dripstone
  does not, random-tick conversion absent.
- No Silk Touch (enchantment system absent), no instrument
  field on `BlockProps` (flute unrepresentable), support
  predicates (`sapling_can_survive_on`) do not include clay for
  azalea/propagule.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Map colour | 9 CLAY | 19 | data error, XS |
| Hardness/blast/tool/gate | 0.6/0.6 shovel, no gate | same | ✓ |
| Loot / recipe | 4 balls; 4 balls → clay | same | ✓ |
| Silk Touch | self-drop | absent (no enchants) | system |
| Smelting | → terracotta; ball → brick | no furnace | system |
| Generation | disks + lush caves + structures | none | system |
| Mud conversion | dripstone 45/256/random tick | absent | system |
| Instrument | flute | no field | schema |
| Plant support | azalea/propagule/dripleaf | not in predicate | XS when those land |
| Enderman holdable | yes | no enderman | deferred |

## 4. Plan (dependency order)

1. **XS data**: map colour 19 → 9; pin test asserting clay props
   (blast/map/sound/no-gate) so the arm cannot silently drift.
2. **Furnace wave**: smelting rows clay → terracotta and
   clay_ball → brick with XP values; unblocks bricks/flower pot.
3. **Terrain**: underwater clay disks in rivers/lakes (needs
   river/lake shaping first — do not fake with random scatter);
   lush caves biome + pond floors/blobs with the pinned
   parameters above.
4. **Dripstone wave**: pointed dripstone + mud conversion random
   tick at 45/256, dimension-gated.
5. **Schema**: `instrument` field (flute) with note-block wave;
   clay in azalea/propagule support predicate when those
   plantings land; Silk Touch with enchantment context.

## 5. Owner questions

- `--` after map fix + pin test at family criteria, or held
  until furnace + generation give clay a survival loop?
- Disk generation before or after river shaping exists?
