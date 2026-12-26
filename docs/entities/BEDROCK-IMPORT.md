# Bedrock Vanilla Entity Model Importer

`ZaCraftntion` includes a zero-dependency pure-Rust importer (`crates/zc-entities/src/bedrock.rs` + `crates/zc-entities/src/jsonc.rs`) that reads Mojang's official Minecraft Bedrock `resource_pack/` format directly from an **external, user-supplied directory** at runtime.

**Licensing & Asset Hygiene:** No Mojang models, entity definitions, animations, or textures are bundled in this repository. When no external Bedrock pack directory is supplied (or for mobs absent from Bedrock Edition), `ZaCraftntion` and `entity_preview` automatically fall back to the built-in procedural articulated mob models and procedural/heat-map textures.

## Verified Import Audit (`Mojang/bedrock-samples`)

Audited against sparse `resource_pack/` from `https://github.com/Mojang/bedrock-samples` (commit `8f675ac`) via `entity_preview --self-test --bedrock-pack <dir>`:

| Metric | Exact Count | Notes |
| --- | ---: | --- |
| Geometry files parsed (`models/entity/*.geo.json`) | **194** | 114 modern `1.12.0+` + 80 legacy `1.8.0`/`1.10.0` (0 parse errors) |
| Unique geometry definitions | **225** | Includes `:parent` inheritance flattening |
| Client entity files parsed (`entity/*.entity.json`) | **182** | 133 unique entity IDs (0 parse errors) |
| Animation files parsed (`animations/*.animation.json`) | **144** | 539 unique animation clips (0 parse errors) |
| Entity textures in `textures/entity/` | **1702** | 718 `.png` + 984 `.tga` |
| Mapped `MOB_DEFS` mobs | **83 / 85** | 100% of Bedrock-present mobs resolve geometry + texture |
| Decoded mob textures (`load_bedrock_entity_textures`) | **83 / 83** | 73 `.png` (incl. `frog` `48×48`, `sniffer` `192×192`) + 10 `.tga` |
| Missing mobs (procedural fallback) | **2 / 85** | `giant`, `illusioner` (Java-only mobs not in Bedrock Edition) |

## Supported Bedrock Formats

1. **JSONC Parser (`zc-entities/src/jsonc.rs`)**: Pure-Rust, `#![forbid(unsafe_code)]`, handles UTF-8 BOM, `//` line comments, `/* */` block comments, trailing commas, and Unicode escapes (depth cap `64`).
2. **Geometry (`models/entity/*.geo.json`)**:
   - Modern `1.12.0+` (`"minecraft:geometry"` array with `description.identifier`, `texture_width`, `texture_height`, `bones`, `cubes`, `pivot`, `rotation`, `inflate`, `mirror`).
   - Legacy `1.8.0` / `1.10.0` (`"geometry.<name>"` and `"geometry.<child>:geometry.<parent>"` inheritance chains).
   - Both box UV `[u, v]` cuboid nets and per-face UV maps (`north`, `south`, `east`, `west`, `up`, `down` with `uv` + `uv_size`).
   - Converts Bedrock pixel coordinates (`1/16` block scale) into `ZaCraftntion` articulated `BedrockBox` lists with exact per-face `BedrockFaceUv` coordinates.
3. **Client Entities (`entity/*.entity.json`)**: Maps `minecraft:client_entity.description` (`identifier`, `geometry`, `textures`, `animations`) and translates Bedrock identifier renames (`evoker -> minecraft:evocation_illager`, `tropical_fish -> minecraft:tropicalfish`, `zombified_piglin -> minecraft:zombie_pigman`, `villager -> minecraft:villager_v2`, `zombie_villager -> minecraft:zombie_villager_v2`).
4. **Animations (`animations/*.animation.json`)**: Parses bone `rotation`, `position`, and `scale` channels (static vectors, keyframe maps, and Molang walk-swing expressions) and applies pose + baby scaling in `BedrockPack::build_mob_boxes`.
5. **External Texture Loader (`zc-render/src/entity_textures.rs`)**: `load_bedrock_entity_textures` loads `.png` and 24/32-bit uncompressed or RLE `.tga` entity textures from the external pack directory with strict canonical root containment and symlink rejection.

## Usage

Clone Mojang's `resource_pack/` outside this repository and pass it to `entity_preview`:

```bash
git clone --depth 1 --filter=blob:none --sparse https://github.com/Mojang/bedrock-samples.git /tmp/bedrock-samples
git -C /tmp/bedrock-samples sparse-checkout set resource_pack/models/entity resource_pack/entity resource_pack/animations resource_pack/textures/entity

# Interactive preview with Bedrock models + textures (falls back to procedural for giant & illusioner):
cargo run -p zc-render --example entity_preview -- --bedrock-pack /tmp/bedrock-samples --mob villager

# Headless self-test audit across all 85 mobs x 7 animations:
cargo run -p zc-render --example entity_preview -- --self-test --bedrock-pack /tmp/bedrock-samples
```

## Complete 85-Mob Mapping Table

| # | `ZaCraftntion` Mob | Bedrock Entity ID | Geometry ID | Default Texture | Anim Clips | Status |
| ---: | --- | --- | --- | --- | ---: | --- |
| 1 | `zc:allay` | `minecraft:allay` | `geometry.allay` | `textures/entity/allay/allay.png` | 6 | Mapped (.png) |
| 2 | `zc:armadillo` | `minecraft:armadillo` | `geometry.armadillo` | `textures/entity/armadillo.png` | 16 | Mapped (.png) |
| 3 | `zc:axolotl` | `minecraft:axolotl` | `geometry.axolotl` | `textures/entity/axolotl/axolotl_blue.png` | 15 | Mapped (.png) |
| 4 | `zc:bat` | `minecraft:bat` | `geometry.bat_v2` | `textures/entity/bat_v2.png` | 2 | Mapped (.png) |
| 5 | `zc:bee` | `minecraft:bee` | `geometry.bee` | `textures/entity/bee/bee.png` | 7 | Mapped (.png) |
| 6 | `zc:blaze` | `minecraft:blaze` | `geometry.blaze` | `textures/entity/blaze.tga` | 2 | Mapped (.tga) |
| 7 | `zc:bogged` | `minecraft:bogged` | `geometry.skeleton.bogged` | `textures/entity/skeleton/bogged.png` | 18 | Mapped (.png) |
| 8 | `zc:breeze` | `minecraft:breeze` | `geometry.breeze` | `textures/entity/breeze/breeze.png` | 16 | Mapped (.png) |
| 9 | `zc:camel` | `minecraft:camel` | `geometry.camel` | `textures/entity/camel/camel.png` | 14 | Mapped (.png) |
| 10 | `zc:cat` | `minecraft:cat` | `geometry.cat` | `textures/entity/cat/white.png` | 12 | Mapped (.png) |
| 11 | `zc:cave_spider` | `minecraft:cave_spider` | `geometry.spider` | `textures/entity/spider/cave_spider.tga` | 3 | Mapped (.tga) |
| 12 | `zc:chicken` | `minecraft:chicken` | `geometry.chicken` | `textures/entity/chicken.png` | 4 | Mapped (.png) |
| 13 | `zc:cod` | `minecraft:cod` | `geometry.cod` | `textures/entity/fish/cod.png` | 2 | Mapped (.png) |
| 14 | `zc:copper_golem` | `minecraft:copper_golem` | `geometry.copper_golem` | `textures/entity/copper_golem/copper_golem.png` | 14 | Mapped (.png) |
| 15 | `zc:cow` | `minecraft:cow` | `geometry.cow` | `textures/entity/cow/cow.png` | 4 | Mapped (.png) |
| 16 | `zc:creaking` | `minecraft:creaking` | `geometry.creaking` | `textures/entity/creaking/creaking.png` | 10 | Mapped (.png) |
| 17 | `zc:creeper` | `minecraft:creeper` | `geometry.creeper` | `textures/entity/creeper/creeper.png` | 3 | Mapped (.png) |
| 18 | `zc:dolphin` | `minecraft:dolphin` | `geometry.dolphin` | `textures/entity/dolphin.png` | 2 | Mapped (.png) |
| 19 | `zc:donkey` | `minecraft:donkey` | `geometry.horse.v3` | `textures/entity/horse2/donkey.png` | 6 | Mapped (.png) |
| 20 | `zc:drowned` | `minecraft:drowned` | `geometry.zombie.drowned` | `textures/entity/zombie/drowned.tga` | 19 | Mapped (.tga) |
| 21 | `zc:elder_guardian` | `minecraft:elder_guardian` | `geometry.guardian` | `textures/entity/guardian.png` | 5 | Mapped (.png) |
| 22 | `zc:ender_dragon` | `minecraft:ender_dragon` | `geometry.dragon` | `textures/entity/dragon/dragon.tga` | 5 | Mapped (.tga) |
| 23 | `zc:enderman` | `minecraft:enderman` | `geometry.enderman` | `textures/entity/enderman/enderman.tga` | 10 | Mapped (.tga) |
| 24 | `zc:endermite` | `minecraft:endermite` | `geometry.endermite` | `textures/entity/endermite.png` | 1 | Mapped (.png) |
| 25 | `zc:evoker` | `minecraft:evocation_illager` | `geometry.evoker` | `textures/entity/illager/evoker.png` | 6 | Mapped (.png) |
| 26 | `zc:fox` | `minecraft:fox` | `geometry.fox` | `textures/entity/fox/fox.png` | 16 | Mapped (.png) |
| 27 | `zc:frog` | `minecraft:frog` | `geometry.frog` | `textures/entity/frog/temperate_frog.png` | 7 | Mapped (.png) |
| 28 | `zc:ghast` | `minecraft:ghast` | `geometry.ghast` | `textures/entity/ghast/ghast.png` | 2 | Mapped (.png) |
| 29 | `zc:giant` | `minecraft:giant` | `—` | `—` | 0 | Fallback (Java-only) |
| 30 | `zc:glow_squid` | `minecraft:glow_squid` | `geometry.squid` | `textures/entity/glow_squid/glow_squid.tga` | 2 | Mapped (.tga) |
| 31 | `zc:goat` | `minecraft:goat` | `geometry.goat` | `textures/entity/goat/goat.png` | 4 | Mapped (.png) |
| 32 | `zc:guardian` | `minecraft:guardian` | `geometry.guardian` | `textures/entity/guardian.png` | 5 | Mapped (.png) |
| 33 | `zc:happy_ghast` | `minecraft:happy_ghast` | `geometry.happy_ghast` | `textures/entity/happy_ghast/ghastling.png` | 4 | Mapped (.png) |
| 34 | `zc:hoglin` | `minecraft:hoglin` | `geometry.hoglin` | `textures/entity/hoglin/hoglin.png` | 4 | Mapped (.png) |
| 35 | `zc:horse` | `minecraft:horse` | `geometry.horse.v3` | `textures/entity/horse2/horse_brown.png` | 6 | Mapped (.png) |
| 36 | `zc:husk` | `minecraft:husk` | `geometry.zombie.husk` | `textures/entity/zombie/husk.png` | 20 | Mapped (.png) |
| 37 | `zc:illusioner` | `minecraft:illusioner` | `—` | `—` | 0 | Fallback (Java-only) |
| 38 | `zc:iron_golem` | `minecraft:iron_golem` | `geometry.irongolem` | `textures/entity/iron_golem.png` | 9 | Mapped (.png) |
| 39 | `zc:llama` | `minecraft:llama` | `geometry.llama` | `textures/entity/llama/llama_creamy.png` | 4 | Mapped (.png) |
| 40 | `zc:magma_cube` | `minecraft:magma_cube` | `geometry.magma_cube_v2` | `textures/entity/slime/magmacube_v2.tga` | 1 | Mapped (.tga) |
| 41 | `zc:mooshroom` | `minecraft:mooshroom` | `geometry.mooshroom` | `textures/entity/cow/mooshroom.png` | 4 | Mapped (.png) |
| 42 | `zc:mule` | `minecraft:mule` | `geometry.horse.v3` | `textures/entity/horse2/mule.png` | 6 | Mapped (.png) |
| 43 | `zc:ocelot` | `minecraft:ocelot` | `geometry.ocelot` | `textures/entity/cat/blackcat.png` | 7 | Mapped (.png) |
| 44 | `zc:panda` | `minecraft:panda` | `geometry.panda` | `textures/entity/panda/panda.png` | 11 | Mapped (.png) |
| 45 | `zc:parrot` | `minecraft:parrot` | `geometry.parrot` | `textures/entity/parrot/parrot_blue.png` | 7 | Mapped (.png) |
| 46 | `zc:phantom` | `minecraft:phantom` | `geometry.phantom` | `textures/entity/phantom.tga` | 3 | Mapped (.tga) |
| 47 | `zc:pig` | `minecraft:pig` | `geometry.pig` | `textures/entity/pig/pig.png` | 4 | Mapped (.png) |
| 48 | `zc:piglin` | `minecraft:piglin` | `geometry.piglin` | `textures/entity/piglin/piglin.png` | 22 | Mapped (.png) |
| 49 | `zc:piglin_brute` | `minecraft:piglin_brute` | `geometry.piglin` | `textures/entity/piglin/piglin_brute.png` | 16 | Mapped (.png) |
| 50 | `zc:pillager` | `minecraft:pillager` | `geometry.pillager` | `textures/entity/pillager.png` | 22 | Mapped (.png) |
| 51 | `zc:polar_bear` | `minecraft:polar_bear` | `geometry.polarbear` | `textures/entity/polar_bear.png` | 4 | Mapped (.png) |
| 52 | `zc:pufferfish` | `minecraft:pufferfish` | `geometry.pufferfish.small` | `textures/entity/fish/pufferfish.png` | 3 | Mapped (.png) |
| 53 | `zc:rabbit` | `minecraft:rabbit` | `geometry.rabbit` | `textures/entity/rabbit/brown.png` | 3 | Mapped (.png) |
| 54 | `zc:ravager` | `minecraft:ravager` | `geometry.ravager` | `textures/entity/illager/ravager.png` | 8 | Mapped (.png) |
| 55 | `zc:salmon` | `minecraft:salmon` | `geometry.salmon` | `textures/entity/fish/salmon.png` | 2 | Mapped (.png) |
| 56 | `zc:sheep` | `minecraft:sheep` | `geometry.sheep` | `textures/entity/sheep/sheep.tga` | 6 | Mapped (.tga) |
| 57 | `zc:shulker` | `minecraft:shulker` | `geometry.shulker` | `textures/entity/shulker/shulker_undyed.png` | 3 | Mapped (.png) |
| 58 | `zc:silverfish` | `minecraft:silverfish` | `geometry.silverfish` | `textures/entity/silverfish.png` | 1 | Mapped (.png) |
| 59 | `zc:skeleton` | `minecraft:skeleton` | `geometry.skeleton` | `textures/entity/skeleton/skeleton.png` | 18 | Mapped (.png) |
| 60 | `zc:skeleton_horse` | `minecraft:skeleton_horse` | `geometry.horse.v3` | `textures/entity/horse2/horse_skeleton.png` | 6 | Mapped (.png) |
| 61 | `zc:slime` | `minecraft:slime` | `geometry.slime` | `textures/entity/slime/slime.png` | 0 | Mapped (.png) |
| 62 | `zc:sniffer` | `minecraft:sniffer` | `geometry.sniffer` | `textures/entity/sniffer/sniffer.png` | 9 | Mapped (.png) |
| 63 | `zc:snow_golem` | `minecraft:snow_golem` | `geometry.snowgolem` | `textures/entity/snow_golem.png` | 3 | Mapped (.png) |
| 64 | `zc:spider` | `minecraft:spider` | `geometry.spider` | `textures/entity/spider/spider.tga` | 3 | Mapped (.tga) |
| 65 | `zc:squid` | `minecraft:squid` | `geometry.squid` | `textures/entity/squid.png` | 2 | Mapped (.png) |
| 66 | `zc:stray` | `minecraft:stray` | `geometry.skeleton.stray` | `textures/entity/skeleton/stray.png` | 18 | Mapped (.png) |
| 67 | `zc:strider` | `minecraft:strider` | `geometry.strider` | `textures/entity/strider/strider.png` | 5 | Mapped (.png) |
| 68 | `zc:tadpole` | `minecraft:tadpole` | `geometry.tadpole` | `textures/entity/tadpole/tadpole.png` | 1 | Mapped (.png) |
| 69 | `zc:trader_llama` | `minecraft:trader_llama` | `geometry.llama.v1.8` | `textures/entity/llama/llama_creamy.png` | 4 | Mapped (.png) |
| 70 | `zc:tropical_fish` | `minecraft:tropicalfish` | `geometry.tropicalfish_a` | `textures/entity/fish/tropical_a.png` | 2 | Mapped (.png) |
| 71 | `zc:turtle` | `minecraft:turtle` | `geometry.turtle` | `textures/entity/sea_turtle.png` | 5 | Mapped (.png) |
| 72 | `zc:vex` | `minecraft:vex` | `geometry.vex` | `textures/entity/vex/vex.png` | 18 | Mapped (.png) |
| 73 | `zc:villager` | `minecraft:villager_v2` | `geometry.villager_v2` | `textures/entity/villager2/biomes/biome_plains.png` | 7 | Mapped (.png) |
| 74 | `zc:vindicator` | `minecraft:vindicator` | `geometry.vindicator` | `textures/entity/vindicator.png` | 6 | Mapped (.png) |
| 75 | `zc:wandering_trader` | `minecraft:wandering_trader` | `geometry.villager_v2` | `textures/entity/wandering_trader.png` | 4 | Mapped (.png) |
| 76 | `zc:warden` | `minecraft:warden` | `geometry.warden` | `textures/entity/warden/warden.png` | 19 | Mapped (.png) |
| 77 | `zc:witch` | `minecraft:witch` | `geometry.villager.witch` | `textures/entity/witch.png` | 4 | Mapped (.png) |
| 78 | `zc:wither` | `minecraft:wither` | `geometry.witherBoss` | `textures/entity/wither_boss/wither.png` | 3 | Mapped (.png) |
| 79 | `zc:wither_skeleton` | `minecraft:wither_skeleton` | `geometry.skeleton.wither` | `textures/entity/skeleton/wither_skeleton.png` | 18 | Mapped (.png) |
| 80 | `zc:wolf` | `minecraft:wolf` | `geometry.wolf` | `textures/entity/wolf/wolf.png` | 10 | Mapped (.png) |
| 81 | `zc:zoglin` | `minecraft:zoglin` | `geometry.hoglin` | `textures/entity/zoglin/zoglin.png` | 4 | Mapped (.png) |
| 82 | `zc:zombie` | `minecraft:zombie` | `geometry.zombie` | `textures/entity/zombie/zombie.png` | 20 | Mapped (.png) |
| 83 | `zc:zombie_horse` | `minecraft:zombie_horse` | `geometry.horse.v3` | `textures/entity/horse2/horse_zombie.png` | 6 | Mapped (.png) |
| 84 | `zc:zombie_villager` | `minecraft:zombie_villager_v2` | `geometry.zombie.villager_v2` | `textures/entity/zombie_villager2/zombie-villager.png` | 40 | Mapped (.png) |
| 85 | `zc:zombified_piglin` | `minecraft:zombie_pigman` | `geometry.pigzombie` | `textures/entity/pig/pigzombie.png` | 19 | Mapped (.png) |
