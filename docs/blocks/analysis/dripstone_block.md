# dripstone_block — deep analysis

Status: landed in the current working tree as state 818
(concurrent parent wave), with Faithful tile 345 and a
block-item row. The static cube is nearly exact — one data
error (map colour) — but the block's identity is entirely
absent: in Minecraft this is the growth substrate for
pointed dripstone (water above → stalactite grows beneath,
stalagmite below; lava above → renewable lava via cauldron;
mud above → clay), and neither pointed dripstone, cauldrons,
nor dripstone-cave generation exist here. Today it is a
creative-only decorative cube.

Target baseline: local structured dump, Minecraft 26.1
cross-checked against 1.21.11; both agree exactly. Wiki
semantics for growth/trades. Later-version additions
(26.2 sulfur-cube archetype "Slow Bouncy") are outside the
1,168-block / 26.1 list and recorded only.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- One block, one state, no properties. 26.1 block id 1106,
  state 27755; 1.21.11 block id 1104, state 27553.
- Full opaque cube: hardness 1.5, blast resistance **1.0**
  (not stone's 6.0 — unusually fragile for a rock block),
  `filterLight` 15, `emitLight` 0, full-cube collision and
  face occlusion.
- Tool: `mineable/pickaxe`; **any pickaxe** harvests it
  (dump `harvestTools` = all seven pickaxes, wooden and
  golden included). Without a pickaxe: no drop. Breaking:
  hand/wrong tool 7.5 s, wooden 1.15 s, stone 0.6 s,
  copper 0.45 s, iron 0.4 s, diamond 0.3 s, netherite
  0.25 s, golden 0.2 s.
- Drops itself ×1; stack 64. No XP, Fortune cannot
  multiply a single self-drop, Silk Touch is a no-op.
- Map colour **48 TERRACOTTA_BROWN** (muted terracotta
  palette, same family trap as calcite 36 / terracotta
  36–51 — not dye brown 26). Note-block instrument: bass
  drum. Dedicated `dripstone_block` sound type
  (`block.dripstone_block.break/place/hit/step/fall`),
  not generic stone.
- Non-flammable, does not catch fire from lava, not fuel,
  normal piston push reaction, redstone-conducting opaque
  cube, valid spawn surface, no gravity, no random tick
  of its own, not replaceable, default friction 0.6.
- Block tags (JE): `mineable/pickaxe` only. Notably it is
  **not** in `base_stone_overworld` / ore-replaceable
  tags — ores do not generate into it, and it is not a
  cobblestone substitute in recipes.
- Obtaining:
  1. **Crafting:** 4 pointed dripstone in a 2×2 square →
     1 dripstone block (inventory-legal,
     `needs_table: false`). One-way: the block never
     uncrafts back into pointed dripstone.
  2. **Generation:** dripstone caves biome — floors,
     ceilings, stalactite/stalagmite/stalagnate columns,
     including underwater. Since 1.18 it generates
     **only** in that biome (the pre-1.18 rare dripstone
     clusters in other caves were removed; do not clone
     them).
  3. **Trade:** journeyman mason sells 4 dripstone blocks
     for 1 emerald (29% JE chance the trade is offered,
     16 in stock, 10 villager XP, price multiplier 0.05).
- Identity behaviour — growth substrate. The block itself
  has no tick; the pointed dripstone hanging beneath it
  does the work, keyed on what sits **above** the
  dripstone block:
  - Water source (or waterlogged block, JE) above +
    pointed dripstone tip hanging below → the stalactite
    slowly grows downward (mean ≈ one block per ~5
    in-game days [verify exact random-tick probability
    against decompiled `PointedDripstoneBlock`]) up to
    8 blocks, and a stalagmite grows upward from a solid
    floor within ~11 blocks below the tip; each growth
    step goes to one or the other. This is the renewable
    loop for both pointed dripstone and (via the 4→1
    recipe) the block itself.
  - Lava source above → drips fill a cauldron below the
    tip with lava: the only renewable lava source.
  - Water above + cauldron below → cauldron fills with
    water.
  - Mud above a block with pointed dripstone hanging
    underneath → mud converts to clay (45/256 per random
    tick, mean ≈ 388 s; pinned in `clay.md`).
  - Negatives: flowing (non-source) water/lava above does
    not drive growth/drips; the block alone with nothing
    hanging below grows nothing — a starter pointed
    dripstone must be placed first.

## Current behaviour in ZaCraftntion

- State 818 `opaque_cube("zc:dripstone_block", 1.5,
  ToolTag::Pickaxe)` (`crates/zc-registry/src/builtin.rs`),
  props arm: blast 1.0, map colour **26**, `SoundGroup::Stone`,
  `ToolTier::Wood` + `requires_correct_tool` — so hardness,
  blast, and the any-pickaxe gate are all correct.
- Faithful tile 345 (`crates/zc-meshing/src/tiles.rs`),
  present in both bundled packs; `dripstone_block.png`
  verified in f32 and f64 clones. Single tile all faces,
  matching Minecraft's model.
- Block item row exists (`crates/zc-items/src/lib.rs:623`),
  stack 64, self-drop via schema default. `/give
  dripstone_block` resolves.
- No recipe mentions it; no pointed dripstone block or
  item exists anywhere in registry/items/behavior (grep:
  zero hits outside this block's own rows).
- No cauldron, no drip/mud-conversion logic; mud (313)
  exists but nothing converts it to clay.
- Terrain has five surface biomes (Ocean/Plains/Forest/
  Desert/RockyHills, `crates/zc-terrain/src/config.rs`)
  and no cave biomes at all — no dripstone caves, no
  generation of this block anywhere.
- No `instrument` field on `BlockProps` (shared note-block
  blocker), no dedicated sound group, no villager trading.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row | 1.5 / blast 1.0, any-pickaxe gate, opaque, self-drop, stack 64 | exact | — |
| Map colour | 48 TERRACOTTA_BROWN | 26 (dye brown) | XS data bug |
| Sound | dedicated `dripstone_block` type | generic Stone | small |
| Instrument | bass drum | no field | shared |
| Recipe | 4 pointed dripstone 2×2 → 1 | absent; ingredient block absent | identity |
| Pointed dripstone | 20 states (thickness×5 × direction×2 × waterlogged), growth, falling damage, drips | absent entirely | identity system |
| Growth substrate | water above grows stalactite+stalagmite | nothing hangs, nothing grows | identity |
| Renewable lava / water | lava/water above + cauldron below | no cauldron, no drips | system |
| Mud → clay | 45/256 per random tick | absent | system |
| Generation | dripstone caves only (floors/ceilings/columns, underwater) | no cave biomes; creative-only | High |
| Trade | mason 4-for-1 emerald | no trading | deferred |
| Pin tests | — | zero tests name the block | XS |

## Dependency-ordered plan

1. **XS data pass** (zc-registry): map colour 26 → 48,
   pin test naming hardness/blast/gate/map so the row
   cannot silently drift (same silent-error class as the
   wool/calcite colours). Dedicated `SoundGroup` variant
   can ride the next sound-group batch; do not invent
   audio samples.
2. **Pointed dripstone wave** (registry + meshing +
   physics + behavior): 20 states, thickness-dependent
   sub-box geometry (custom-model infrastructure shared
   with candle/lever/stairs), support rules, falling
   stalactite entity with landing damage, stalagmite
   landing damage. This unblocks the 4→1 recipe
   (`needs_table: false`) and makes the block renewable
   in principle.
3. **Growth + drip engine** (zc-behavior): random-tick
   growth keyed on fluid above the substrate block,
   cauldron drip filling (water and lava), mud→clay
   conversion. Needs cauldron block + fluid-level states
   and the exact growth probability verified from
   decompiled data, not the Wiki mean.
4. **Dripstone caves generation** (zc-terrain): cave-biome
   layer with dripstone floors/ceilings/columns and the
   copper-ore density bonus recorded in `copper_ore.md`.
   Must not be faked as an ore-style depth band in stone.
5. **Consumers**: mason trade with the trading system;
   bass-drum instrument with the note-block `instrument`
   field.

## Owner questions

- `--` criteria: recommended held until pointed dripstone
  + growth loop + recipe land (the cube alone is an
  unobtainable decoration); or is cube-exact + generation
  enough?
- Does the pointed-dripstone wave jump the queue ahead of
  other custom-model families (candle/stairs/door), given
  it also unlocks renewable lava and mud→clay?
- Cave biomes are a terrain-architecture decision (3D
  biome volume vs surface-only): dripstone/lush/deep-dark
  all wait on it — record timing with the deepslate
  stratification question from `tuff.md`/`deepslate.md`.

Uncertainties flagged, not invented: exact growth
random-tick probability and stalagmite range constants
`[verify decompiled]`; 26.2 sulfur-cube archetype is
outside the 26.1 baseline.
