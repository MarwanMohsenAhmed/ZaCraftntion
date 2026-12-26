# packed_ice — deep analysis

Status: landed in the current working tree as state 823, with
Faithful tile 349 and a block-item row. The static row is
nearly exact — opaque cube, 0.5/0.5, glass sound, silk-only
drop, friction 0.98 recorded — but the identity is not live:
nothing in movement reads the friction value, so packed ice
is not slippery, and there is no survival source (no recipe,
no generation, no Silk Touch). One static value is wrong:
map colour landed 8, Minecraft is **5 ICE**.

Target baseline is the local structured dump used by the
block programme: Minecraft 26.1, cross-checked against
1.21.11. Both agree exactly for this block. Later-version
additions (packed-ice bricks/slab/stairs/wall/chiseled family,
dedicated ice sounds, ice-cave generation) are outside the
current 1,168-block / 26.1 list and are recorded at the end,
not counted as current gaps.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- One block, one state, no properties. 26.1 block id 556,
  state 12914; 1.21.11 block id 554, state 12712.
- Full **opaque** cube — the defining contrast with plain
  ice (transparent, `filterLight` 1): packed ice is
  `transparent: false`, `filterLight` 15, `emitLight` 0,
  full-cube bounding box, collision and face occlusion on
  all six faces, redstone-conducting, valid spawn surface.
- Hardness 0.5, blast resistance 0.5. Tool
  `mineable/pickaxe`, pickaxe fastest, but there is **no
  harvest gate in the usual sense**: the block drops
  **nothing** unless mined with a Silk Touch tool (any tool
  type carrying the enchantment works; pickaxe is merely
  fastest). Fortune does nothing. Stack 64, no XP.
- **Never melts** — at any block-light level, next to lava,
  torches, or glowstone — and breaking it never leaves
  water behind. This is the whole point of the block versus
  plain ice (melts at block light > 11, leaves water when
  broken over a solid block). No random tick, no gravity,
  not replaceable, non-flammable, does not catch from lava,
  not fuel, normal piston push (movable, sticky-pullable).
- **Friction 0.98** (default block 0.6), identical to plain
  ice and frosted ice; blue ice is slipperier at **0.989**.
  Entities on top slide, including dropped items. A
  non-full block of half-block height or less placed on top
  inherits the slipperiness for most entities in Java
  (boats excluded by a known bug). Boat top speed on packed
  ice ≈ 40 blocks/s, same as plain ice; only blue ice
  raises it (≈ 72.7 blocks/s).
- Map colour **5 ICE**. Note-block instrument: **chime**
  (shared with plain/blue ice; not derivable from the glass
  sound type). Sound type is `glass` in 26.1
  (`block.glass.*`, pitch 0.8 break/place).
- Crafting chain, both one-way (compression, not storage —
  never craftable back):
  - 9 ice → 1 packed ice (3×3, table).
  - 9 packed ice → 1 blue ice (3×3, table), so one blue
    ice costs 81 ice through the full chain.
- Natural generation / obtaining in 26.1:
  - Ice spikes biome spikes; frozen peaks; iceberg bodies
    in frozen oceans (blue ice lines the undersides);
    igloo windows; snowy-plains village piles and some
    houses/meeting points; ancient cities (placed blocks
    plus ice-box chest loot 2–6).
  - Wandering trader sells 1 packed ice for 1 emerald.
  - Silk Touch mining of any of the above, or of crafted
    blocks.
- Consumers / tags worth pinning before systems land:
  - `#geode_invalid_blocks` includes packed ice (geode
    attempts fail on it) — shared with ice/blue ice.
  - Not a beacon base, not an enchanting power source,
    does not freeze adjacent water, does not form from
    water under any condition (only plain ice freezes).
  - Snow layers / snow golem trails: packed ice is a full
    solid top face, so placement on top is ordinary; it
    does not melt snow above it.

## Current ZaCraftntion behaviour

- Registry: state 823, `opaque_cube("zc:packed_ice", 0.5,
  ToolTag::Pickaxe)` in `crates/zc-registry/src/builtin.rs`;
  props arm sets blast 0.5, map colour **8** (wrong, see
  below), `SoundGroup::Glass`, `drop = None` (silk-only
  comment), `friction = 0.98`. No harvest gate flags, which
  is correct for a silk-only drop: the drop suppression is
  the gate.
- Meshing/render: tile 349 `packed_ice`, Faithful
  `packed_ice.png` present in both bundled packs (32x/64x)
  and in the upstream f32 clone; opaque layer, full-cube
  occlusion, so it renders as the opaque pale-blue cube it
  should be. No tint.
- Item: `block_item("zc:packed_ice", PACKED_ICE)` in
  `crates/zc-items/src/lib.rs`, stack 64 via the default.
  `/give packed_ice` resolves; creative placement works.
- **Friction is data only.** `BlockProps.friction` exists
  (default 0.6, ice family 0.98) but no consumer reads it:
  `zc-sim` movement and `zc-physics` use fixed ground
  damping constants, and `zc-entities` never queries the
  ground block's props. Walking on packed ice feels
  identical to stone. The same hole covers plain ice
  (826), blue ice (824 — which additionally landed with
  friction 0.98 instead of Minecraft's 0.989), and the
  future slime block (0.8).
- No recipes mention ice or packed ice: neither
  9 ice → packed ice nor 9 packed ice → blue ice exists,
  although all three block items exist today, so both
  recipes are representable now.
- No generation: `zc-terrain` has no ice spikes, frozen
  peaks, frozen ocean/icebergs, igloos, snowy villages, or
  ancient cities; the biome set (Ocean/Plains/Forest/
  Desert/RockyHills) has no cold biome at all, and water
  never freezes, so even plain ice has no survival source.
- No Silk Touch / enchantments, so the silk-only drop can
  never pay out in Survival: packed ice is creative-only.
  Correctly, breaking it leaves no water and it never
  melts — but only because no melting system exists for
  plain ice either; the negative is untested, not pinned.
- No boats, no wandering trader, no note-block instrument
  field (chime unrecorded), no geode feature to consume
  the invalid-blocks tag. Zero tests name packed ice.

## Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row (0.5/0.5, opaque, glass sound, silk-only, stack 64) | as spec | exact | — |
| Map colour | 5 ICE | 8 (dye white) | XS data bug |
| Slipperiness | friction 0.98 live in movement, items slide | prop recorded, never read; feels like stone | **identity missing** |
| Blue-ice sibling friction | 0.989 | 0.98 (same arm copied) | XS data bug |
| Recipes 9 ice → packed, 9 packed → blue | table, one-way | absent, all items exist | XS, landable now |
| Survival source | spikes/peaks/icebergs/structures/trader/craft | none; creative-only | high |
| Silk Touch payout | any silk tool drops it | no enchantments; drop never pays | high, shared |
| Never-melts / no-water negative | pinned behaviour | true by absence of melt system, untested | low |
| Half-block slipperiness inheritance | Java rule, boats excluded | no friction consumer at all | deferred with friction |
| Boat speed 40 b/s | identity consumer | no boats | deferred |
| Instrument chime | note-block data | no `instrument` field | shared blocker |
| Geode-invalid tag | packed ice blocks geodes | no geodes/tags | deferred |

## Plan (dependency order)

1. **XS data pass** (`zc-registry`): map colour 8 → 5 on
   packed ice (audit plain ice 826 and blue ice 824 in the
   same pass — both also landed 8; Minecraft ice family is
   5 ICE), blue-ice friction 0.98 → 0.989, pin tests naming
   all three rows so the family stops drifting as one arm.
2. **XS recipes** (`zc-items`): 9 `zc:ice` → 1
   `zc:packed_ice`, 9 `zc:packed_ice` → 1 `zc:blue_ice`,
   both `needs_table: true`, explicitly no reverse recipes
   (compression, not storage — pin the negative so a
   generic 9↔1 sweep never adds the unpack).
3. **Friction consumer** (`zc-sim` + `zc-physics` +
   `zc-entities`): ground-block query under the entity
   footprint reading `props.friction`, feeding the existing
   ground-damping model so 0.98 produces the long slide and
   0.6 stays current feel; apply to player, mobs, and item
   drops. This is the shared seam soul sand (speed factor),
   cobweb (slowdown), and slime (0.8) also need — land it
   once, generically, not as an ice special case. Acceptance:
   stopping distance on packed ice ≫ stone, blue ice >
   packed ice, half-block-on-ice inheritance recorded as a
   follow-up if not in the first cut.
4. **Cold generation** (`zc-terrain`): frozen water surface
   ice in cold biomes first (gives plain ice a source),
   then iceberg/ice-spikes features placing packed ice
   (blue ice undersides). Do not fake with an ore-style
   depth band; packed ice is a surface/structure block.
   Needs the cold-biome decision; sequence with the
   world-height/biome work, not before it.
5. **Silk Touch** with the enchanting wave: silk payout for
   the whole ice family, Fortune explicitly no-op, and the
   plain-ice melt system landing in the same wave so the
   packed-ice never-melts negative becomes a tested
   contrast instead of an accident.
6. **Consumers as their systems land**: boats (40 b/s on
   packed, 72.7 on blue), wandering trader (1 emerald),
   note-block `instrument = chime` field, geode-invalid
   tag, ancient-city/igloo/village structure loot.

## Owner questions

- `--` criteria: recommended held until friction is live
  in movement + recipes + at least one survival source
  (generation or silk payout). The cube row alone is an
  unobtainable, non-slippery block — exactly the
  "looks right, identity missing" class.
- Friction seam scope: player-only first cut, or
  player+mobs+items together (recommended together; item
  sliding is half the ice-road identity)?
- Cold biomes/icebergs timing versus the other
  creative-only families queueing on generation
  (deepslate layer, geodes, badlands).

## Out of scope (later versions, recorded only)

Packed-ice bricks/slab/stairs/wall/chiseled family
(default friction, pickaxe-gated self-drop — a different
identity from packed ice itself), dedicated `packed_ice`
sound type replacing glass sounds, ambient ice singing,
and ice-cave generation. None exist in the 26.1 dump or
the 1,168-block list; do not allocate states for them
until the list is extended.
