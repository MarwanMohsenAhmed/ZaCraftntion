# ice — deep analysis and exact-parity plan

Status: a row landed concurrently in the working tree during this
analysis (state 826, tile 352, block item present); this file audits
that row. No ids are claimed here beyond reporting the concurrent
allocation. Java target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Ice"
(accessed 2026-12-26), current code cited inline.

## 0. Verdict

The concurrent row is a glass clone, and ice is not glass. Correct:
single state, full cube with collision, blast resistance 0.5,
emission 0, no drop without Silk Touch (`drop = None`), friction
data 0.98, stack-64 block item, Faithful tile 352 byte-identical to
the f32/f64 upstream `ice.png` in both packs, and redstone
non-conduction (accidentally, via the Cutout render layer).
Wrong or missing is the identity: hardness landed 0.3 with
`ToolTag::None` instead of 0.5 pickaxe-fastest; opacity landed 0
instead of filterLight **1**; render layer is alpha-tested Cutout
while the Faithful tile is uniformly alpha 190/255, so it renders
effectively opaque instead of translucent; map colour is 8 instead
of **5 ICE**; sound is generic Glass instead of the dedicated ice
sound type. Above the row, nothing that makes ice ice exists yet:
the 0.98 friction is written but consumed by no movement code
(player, mobs, items all use fixed damping), there is no melting
(block light > 11), no freezing of water, no water left behind when
broken without Silk Touch, no 9 ice -> packed ice recipe, no Silk
Touch to collect it, no cold biomes or temperature model to
generate it, and no boats for the 40 m/s ice-road behaviour.

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | 1 (no properties; dump 26.1 block 277, state 6927; 1.21.11 block 276, state 6726) |
| Hardness/blast | 0.5 / 0.5 |
| Tool | pickaxe fastest, **no harvest gate**: hand 0.75 s (15 ticks), wooden 0.4 s, stone 0.2 s, iron 0.15 s, diamond/golden 0.1 s |
| Drops | itself **only** with Silk Touch (any tool type); without Silk, no item and the cell becomes a water source if a movement-blocking block or any fluid is directly below, otherwise air. In the Nether no water is produced (and no smoke, unlike a water bucket) |
| Light | emission 0; filterLight **1** (partial: attenuates light by 1, JE) |
| Transparency | translucent blended rendering; same-block internal faces culled |
| Map colour | **5 ICE** |
| Sound | dedicated `ice` sound type (break/place pitch 0.8, hit 0.25 vol/0.5 pitch, step 0.15 vol) |
| Instrument | harp (default) |
| Friction | **0.98** slipperiness (default block 0.6; blue ice 0.989 is the only higher). Entities and dropped items slide; minecarts excluded. In JE a non-full block placed on top of ice inherits the slipperiness |
| Boats | ridden boats reach ~40 m/s on ice/packed/frosted (8 m/s on water; blue ice 1.8x faster again); ice is placeable in the Nether, enabling 1:8 boat highways |
| Melting | random tick: if block light immediately adjacent on any side is **> 11**, melts into a water source (even with nothing below; Nether: air). Sky light is ignored — sunlight never melts ice. Packed/blue ice never melt |
| Freezing | water source in a snowy biome freezes on random tick if exposed to sky directly above, block light inside the water < 10, and at least one horizontally adjacent non-water block (non-solid counts, even air; waterlogged blocks do not count in JE). Any time of day/weather; rate scales with `randomTickSpeed` |
| Generation | freeze-top-layer feature where temperature < 0.15 at snowfall height: frozen oceans/rivers, snowy beaches, lakes in snowy biomes, exposed mountain aquifers; small surface blobs in frozen peaks; igloo windows (JE); ancient-city ice box. Does not form in cold/deep-cold/deep-frozen ocean biomes |
| Crafting | 9 ice (3x3) -> 1 packed ice; **one-way** — packed ice is not a storage block and never crafts back; same for 9 packed -> blue |
| Other physics | full cube, suffocates, piston-pushable (normal), non-flammable, does not catch from lava, redstone-transparent (non-conductor), renewable |
| Ambient | occasional ambient sounds when surrounded by >= 8 ice horizontally with air above and water below [exact sampling verify] |

Negatives to pin: sunlight never melts it; packed/blue never melt
and never leave water when broken; ice is not craftable from
anything; Fortune does nothing (Silk-or-nothing); not fuel; emits
no redstone power and does not conduct it.

Family context (siblings landed in the same concurrent batch):
packed ice 0.5/0.5 opaque filterLight 15, blue ice 2.8/2.8 opaque,
both Silk-only, map 5 ICE, friction 0.98 / **0.989** respectively,
chime instrument [verify packed/blue]. Frosted ice (age 0-3) is a
separate Frost Walker block, uncollectible even with Silk.

## 2. Current ZaCraftntion

- `builtin.rs:653` `ICE` = state 826 (concurrent, uncommitted at
  analysis time); def row `builtin.rs:2783` is `glass_def("zc:ice")`
  (`builtin.rs:1705`): hardness **0.3**, opacity **0**, emission 0,
  face occlusion NONE, `RenderLayer::Cutout`, FullCube, collision,
  `ToolTag::None`.
- Props arm `builtin.rs:3692`: blast 0.5, **map_color 8**, sound
  Glass, `drop = None` (silk only), friction 0.98. Defaults from
  `apply_minecraft_props` (`builtin.rs:2912`): `sight_opaque =
  opacity == 15` -> false (correct for translucent ice);
  `spawn_surface = collision && FullCube` -> true [verify against
  vanilla spawn rules]; push Normal, non-flammable, no random tick.
- Mining: `break_ticks` (`zc-items/src/lib.rs:778`) with hardness
  0.3 and no tool tag gives 9 ticks for hand and every pickaxe
  alike, vs Minecraft 15 hand / 8 wooden / 4 stone / 3 iron /
  2 diamond-gold. Loot correctly empty (`drop = None`,
  `resolve_loot` has no ice arm), but the viewer break path
  (`zc-render/examples/viewer.rs:680`) always replaces the cell
  with AIR — no water-source replacement, no below-block check.
  No Silk Touch/enchantment context exists anywhere.
- Rendering: tile 352 (`zc-meshing/src/tiles.rs:735`), arm
  `builtin::ICE => ICE`; bundled Faithful 32x/64x `ice.png`
  verified byte-identical to upstream clones, uniform alpha
  190/255. In the Cutout layer that alpha passes the alpha test,
  so ice renders opaque-looking; the Translucent layer exists
  (`zc-registry/src/lib.rs:125`) and mesher culling already skips
  same-id internal faces for Cutout/Translucent
  (`zc-meshing/src/mesher.rs:412`), which is the correct ice
  culling rule once the layer is fixed.
- Friction: `BlockProps.friction` exists (`zc-registry/src/lib.rs:259`,
  doc comment even names ice 0.98) and the arm sets it, but no
  consumer reads it. Player ground movement uses fixed
  `GROUND_FRICTION = 12.0` damping and acceleration-to-cap
  (`zc-sim/src/movement.rs:243`, `zc-physics/src/constants.rs:47`),
  so ice feels identical to stone and sprint-jumping cannot
  accumulate speed past the cap. Mob/item physics
  (`zc-entities/src/physics.rs`) likewise uses fixed drag; item
  drops do not slide. No boat entity exists.
- Behaviour: `random_tick` is false for ice and the dispatcher
  (`zc-behavior/src/lib.rs:545`) has no ice/water-freeze arm; no
  melting, no freezing. Block light is queryable
  (`zc-world` get_block_light), so the melt predicate has its
  input ready. No dimension concept, so the Nether no-water rule
  has nowhere to attach yet.
- Items/recipes: block item present (`zc-items/src/lib.rs:631`);
  no 9 ice -> packed ice recipe and no 9 packed -> blue recipe
  despite all three items existing. Packed/blue arms
  (`builtin.rs:3672-3688`) share the map-colour-8 error, and blue
  ice friction landed 0.98 instead of 0.989.
- Terrain: biomes are Ocean/Plains/Forest/Desert/RockyHills
  (`zc-terrain/src/config.rs:10`) with no temperature field, no
  snow/cold biome, no weather; surface selection never emits ice
  and water surfaces never freeze. Survival source today: none
  (creative/`/give` only; even placed ice cannot be recovered
  without Silk).
- Redstone: `is_redstone_conductor` (`zc-behavior/src/redstone.rs:49`)
  requires Opaque layer, so ice correctly does not conduct — but
  only as a side effect of the wrong render layer; the durable
  explicit conductor flag is the shared glowstone/glass/ice fix.
  No `instrument` field (harp row unrecorded); no `SoundGroup::Ice`
  variant (`zc-registry/src/lib.rs:200`).

## 3. Gaps

1. **Row data wrong in five places (XS)** — hardness 0.3 -> 0.5,
   tool None -> Pickaxe (speed only, `requires_correct_tool`
   stays false), opacity 0 -> 1, map colour 8 -> 5 ICE (packed
   and blue arms too), render layer Cutout -> Translucent. Needs
   a dedicated `ice_def` instead of reusing `glass_def`, plus pin
   tests; glass itself keeps 0.3/opacity 0/cutout, so the two
   must not share a constructor again. Blue ice friction
   0.98 -> 0.989 in the same pass.
2. **Friction is data without behaviour (identity)** — the whole
   point of ice is sliding, and nothing slides. Player movement
   is acceleration-to-cap with fixed damping, which cannot
   express Minecraft's model (per-tick velocity retention scaled
   by ground friction, input acceleration scaled by
   `0.1 * (0.6/friction)^3`-style factor [verify exact JE
   constants], sprint-jump accumulation, non-full-block-on-ice
   inheritance). Mobs and item drops need the same ground-block
   query. This is a movement-model decision, not an ice-only
   patch: soul sand slowdown, cobweb, and slime share the
   ground-surface seam.
3. **No melting (identity)** — random-tick melt at adjacent block
   light > 11 into water source (air in Nether), sky light
   ignored. Inputs exist (block-light grid, random-tick sampler,
   water state 12); needs `random_tick = true` on ice only
   (packed/blue explicitly never) and a behaviour arm. Torch
   beside an ice wall is the acceptance scene.
4. **Break leaves no water** — non-Silk break over a
   movement-blocking block or fluid must leave a water source;
   over air, nothing. The viewer break path hardcodes AIR; the
   replacement rule belongs in the shared edit-application path
   so piston/explosion removal can be audited against vanilla
   [verify which removal paths leave water in JE].
5. **No freezing / no generation / no cold** — water-to-ice
   random tick needs biome temperature + sky exposure + block
   light < 10 + horizontal non-water neighbour; terrain needs a
   cold biome set and freeze-top-layer feature before ice exists
   in survival at all. Do not fake with a depth/height band in
   temperate biomes.
6. **Silk Touch absent (shared)** — ice is uncollectible in
   survival until enchantment context lands; contract pinned:
   Silk on any tool type -> self-drop and no water left behind
   [verify], Fortune no-op.
7. **Recipes absent but landable now (XS)** — 9 ice -> packed
   ice and 9 packed -> blue ice, table recipes, explicitly
   one-way (no reverse arms in any storage-block sweep).
8. **Boats absent** — 40 m/s ice travel and Nether highways wait
   on a boat entity whose ground/water friction model must read
   the same surface data as gap 2; record the target speeds so
   the boat wave does not invent its own.
9. **Sound/instrument/ambient** — dedicated ice sound type and
   harp instrument row wait on `SoundGroup::Ice` + `instrument`
   field + audio engine; ambient ice sounds are a named
   consumer, not a blocker. Mojang samples must not be bundled.

## 4. Plan (dependency order)

1. XS row pass: dedicated `ice_def` (0.5, Pickaxe, opacity 1,
   Translucent, occlusion NONE), map colour 5 on ice/packed/blue,
   blue friction 0.989, pin tests for row + break ticks
   (15/8/4/3/2) + empty loot; visual check of translucency and
   same-id face culling on Vega.
2. XS recipes: 9 ice -> packed, 9 packed -> blue, one-way pins.
3. Melting: `random_tick` on ice, behaviour arm reading adjacent
   block light (> 11 -> water source; dimension flag later for
   Nether air), tests for torch-adjacent melt, sunlight no-melt,
   packed/blue immunity.
4. Break-replacement: shared removal path leaves water source
   when below is movement-blocking or fluid (non-Silk), air
   otherwise; audit piston/explosion paths against JE before
   wiring them in.
5. Ground-surface movement seam: physics/sim query for the block
   under the entity (with JE non-full-block inheritance rule),
   friction-scaled retention/acceleration for player, mobs, and
   item drops; acceptance = slide distance and sprint-jump speed
   on ice vs stone, item stream on ice under water current.
   Coordinate with soul-sand/cobweb/slime so one seam serves all.
6. Cold world: biome temperature model, snowy/frozen biome set,
   freeze-top-layer generation, water freezing random tick
   (sky exposure, block light < 10, horizontal neighbour rule),
   igloo/ancient-city consumers when structures land.
7. Enchantment wave: Silk Touch self-drop (any tool), no water
   left behind; Frost Walker/frosted ice as its own family.
8. Boat entity with surface-friction speeds (40 m/s ice,
   blue-ice multiplier), Nether placement/highway parity once
   dimensions exist; sound type + instrument + ambient last.

Allocation: **0 new states, 0 new tiles, 0 new items** beyond the
concurrent row (826/352/item already allocated); all remaining
work is row correction plus shared systems.

## 5. Owner questions

- `--` criteria: recommended held until row pass + melting +
  break-water + friction behaviour land (the identity quartet);
  freezing/generation and boats are world systems that should
  not hold the block hostage. Owner call.
- Movement model: adopt Minecraft's friction-retention model
  wholesale (changes feel on every block, needs his Windows/Vega
  verdict) vs ice-only damping multiplier on the current
  acceleration-to-cap model (cheaper, sprint-jump accumulation
  will not match vanilla)?
- Translucent ice sorting vs water (ice under/over water
  surfaces) needs a visual verdict once the layer flips; accept
  interim sorting artefacts or hold the flip for a sorting pass?
