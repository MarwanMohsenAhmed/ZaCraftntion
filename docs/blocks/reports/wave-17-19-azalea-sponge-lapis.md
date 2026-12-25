# Waves 17-19 report — azalea leaves, sponge, lapis

Date: 2026-12-25 night run. Registry 538 -> 599, tiles 129 -> 136.
Studied 95 -> 100.

## Landed

- **azalea + flowering azalea leaves** (538-593): descriptor rows,
  untinted pre-coloured, map 7 both (flowering not pink), loot
  variant-exact bush 5% + sticks 2%, compost data 30/50,
  is_flower data (cherry + flowering only), dedicated sound,
  bush material items pulled forward. Props azalea exclusion
  removed in same commit (half-landing trap).
- **Mangrove loot corrected**: propagule rate 0% in Minecraft,
  not 5% - denom 0 guarded, sticks only. Renewal is hanging
  propagule + bone meal (absent system, recorded).
- **Pale/mangrove leaves map fixed**: pale 6 METAL, mangrove 28
  COLOR_RED (were cloned 7). Leaves sound grass type, cherry
  dedicated.
- **sponge / wet_sponge** (594/595): 0.6 hoe cube, own sound.
  Absorption (water removal) and furnace drying deferred -
  inert cubes until fluid-absorption system.
- **lapis_ore / deepslate_lapis_ore / lapis_block** (596-598):
  3/3 and 4.5/3, stone tier required, drops 4-9 lapis lazuli,
  9<->block recipes. XP drop deferred (no XP system), Fortune
  deferred, generation deferred.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.
