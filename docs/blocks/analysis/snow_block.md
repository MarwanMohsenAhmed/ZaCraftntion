# snow_block — deep analysis

## Headline

Static row landed and is exact (state 822, 0.2/0.2, shovel, map 8 SNOW,
snow sound, Faithful `snow.png` tile reused), but the block is
**survival-dead**: it drops `zc:snowball`, and that item does not exist,
there is no loot arm paying the ×4, no harvest gate, and no recipe.
Mining it today pays nothing. The identity consumers — snow layer
family, snow golem construction, snowy generation — are all absent.

## Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

| Property | Value |
|---|---|
| Block id (26.1 / 1.21.11) | 278 / 277, single state (6928 / 6727), no properties |
| Hardness / blast | 0.2 / 0.2 |
| Tool | shovel, **required**: any other tool or hand drops nothing, even Silk Touch on a non-shovel |
| Drop | 4 snowballs; Silk Touch shovel drops the block itself |
| Map colour | 8 SNOW |
| Light | emission 0, filterLight 15 (fully opaque) |
| Stack | 64 |
| Sound | dedicated snow type |
| Recipe | 4 snowballs → 1 snow block (2×2, inventory-legal); **not reversible** — block never uncrafts to snowballs |
| Second recipe | 1 snow block → 6 snow layers (table) |
| Generation | ground cover in ice spikes, grove, snowy slopes, frozen/jagged peaks; igloo walls; snowy village houses; iceberg tops; snowy-house chest loot 1 @ 34.5% |
| Snow golem | 2 snow blocks stacked + carved pumpkin/jack o'lantern head placed **last**; works sideways and upside-down |
| Melting | the full block does **not** melt from light (only snow layers do) — negative pinned |
| Flammability | non-flammable — negative pinned |

Family context: `snow` (layers 1–8, hardness 0.1, filterLight 0) and
`powder_snow` are separate blocks; layer 8 mined with Silk Touch shovel
yields a snow block in Java. Snowball item stacks to 16 and is a
throwable projectile (knockback, no damage except blaze 3).

## Current ZaCraftntion behaviour

- State 822 `opaque_cube("zc:snow_block", 0.2, ToolTag::Shovel)`
  (`crates/zc-registry/src/builtin.rs:2779`), props arm sets blast 0.2,
  map 8, `SoundGroup::Snow`, `drop = Some("zc:snowball")` with comment
  "x4 via loot arm".
- Tile: reuses `SNOW` tile 41 (`crates/zc-meshing/src/tiles.rs:1291`);
  Faithful `snow.png` verified present in both f32/f64 clones and
  bundled packs. 0 new tiles needed — correct, vanilla uses one texture
  on all faces.
- Block item row exists (`crates/zc-items/src/lib.rs:627`), stack 64.
- **Broken:** `zc:snowball` has no item row anywhere in `zc-items`, and
  `resolve_loot` has no snow_block arm — the schema drop key resolves to
  no item, so mining pays nothing at all, with any tool.
- **No harvest gate:** props arm sets no `tool_tier` /
  `requires_correct_tool`, so hand-mining is merely slow, not
  drop-less as in vanilla (moot until the drop pays, then a real bug).
- No recipes: neither 4 snowballs → block nor block → 6 layers (layer
  block itself absent).
- No generation: `zc-terrain` has no snowy biome, no snow cover, no
  igloo/village structures; creative/give only.
- No snow golem: no construction-pattern hook in edit application, no
  golem entity; carved pumpkin exists but triggers nothing.
- Zero tests name snow_block.

## Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | `zc:snowball` item missing; drop pays nothing | H | XS — material row, stack 16 |
| 2 | Loot arm ×4 missing (comment promises it) | H | XS — counted arm in `resolve_loot` |
| 3 | Harvest gate missing (shovel required, hand = no drop) | M | XS — tier Wood + requires_correct_tool |
| 4 | Recipe 4 snowballs → block missing | M | XS — `needs_table: false` |
| 5 | Snow layer family (8 states) + block → 6 layers recipe absent | M | S — layer geometry/support/melt wave |
| 6 | Snow golem construction + entity absent | M | L — pattern hook + mob + snow trail |
| 7 | Snowy generation (biomes/igloo/village/iceberg) absent | M | L — terrain/biome wave |
| 8 | Snowball projectile absent (throw, knockback, blaze damage) | L | M — projectile system |
| 9 | Silk Touch self-drop absent | L | shared enchantment system |
| 10 | No pin tests | L | XS |

Negatives to pin before family sweeps: block does not melt, is not
flammable, never uncrafts to snowballs, plain pumpkin head does not
make a golem (carved/jack only), powder snow is not a substitute in
the golem pattern or recipes.

## Dependency-ordered plan

1. **XS survival loop (zc-items + zc-registry):** snowball item
   (stack 16), loot arm ×4, harvest gate, 4-snowball recipe, pin tests
   (props, gate, loot count, recipe legality). Makes the landed row
   honest.
2. **Snow layer family:** 8 layer states, 2/16-per-layer geometry in
   meshing+physics lockstep, support rules, light-melt random tick,
   layer loot (1 snowball/layer, silk 8-layer → block), block → 6
   layers recipe, snowy-grass/podzol/mycelium state consumers.
3. **Snowy generation:** cold biome + snow cover placement with the
   terrain/biome wave; igloo/village structures later. Do not fake
   with scatter in plains.
4. **Snow golem:** construction pattern check at edit-application
   (head placed last, any orientation), entity, snow trail (needs
   layer family), melt in hot biomes, shear-pumpkin interaction.
5. **Snowball projectile** with the projectile system; blaze damage
   pinned for that wave.

## Owner questions

- `--` after step 1 (survival loop honest) vs held for layer family +
  golem (recommended: held — identity is golem + layers, cube alone is
  a white block).
- Snow layer geometry: reuse slab-style extents table vs multi-box
  model system timing (shared with carpet/candle question).
