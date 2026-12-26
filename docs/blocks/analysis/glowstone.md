# glowstone — deep analysis and exact-parity plan

Status: state 20 landed since the core registry; loot/recipe added
wave 26 after a duplicate-row catch. Java target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft
Wiki "Glowstone" (accessed 2026-12-26), current code cited inline.

## 0. Verdict

Nearly exact as a static row, with one wrong datum and one wrong
redstone identity. Correct: single state, hardness/blast 0.3/0.3,
emission 15, opacity/filterLight 15, full cube with collision,
glass sound, Faithful tile 25 both packs, stack-64 block item,
2-4 dust loot, 4 dust -> block recipe. Wrong: map colour is 18
in tree vs Minecraft **2 SAND**; and glowstone is **transparent**
in Minecraft's redstone model (non-conductor, diagonal wire
cutting rules apply) while ZaCraftntion derives conductor status
from full-cube + Opaque render layer, so our glowstone relays
strong/weak power like stone. Everything else missing is
consumers and sources: no Nether generation, no respawn anchor,
no note-block instrument field (pling), no redstone-lamp recipe,
no Silk/Fortune, no trades/witch/brewing/spectral-arrow chain.

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | 1 (no properties; dump 26.1 block 294, state 7016; 1.21.11 block 293, state 6815) |
| Hardness/blast | 0.3/0.3 |
| Tool | none required; any tool or hand harvests (pickaxe fastest in practice via tool speed classes [verify effective-tool tag]) |
| Drops | 2-4 glowstone dust uniform; Silk Touch drops block itself; Fortune skews toward 4, hard cap 4 (never more) |
| Emission | **15** (maximum), constant |
| Light blocking | filterLight 15; blocks sunlight fully despite "transparent" redstone class |
| Map colour | **2 SAND** |
| Sound | glass |
| Instrument | **pling** (electric piano) under a note block |
| Transparency | transparent for redstone: not a conductor; wire signal can travel up diagonally through/over it, not back down (cutting rules) |
| Other physics | full cube, suffocates, mobs pathfind onto it, blocks beacon beam, piston-pushable (moving-piston form momentarily emits no light), non-flammable, not fuel |
| Crafting | 4 dust (2x2) -> 1 glowstone; glowstone + 4 redstone dust -> redstone lamp; 6 crying obsidian + 3 glowstone -> respawn anchor |
| Respawn anchor | glowstone block charges it (+1 charge, max 4); dispenser facing anchor auto-charges when powered; comparator reads 3/7/11/15 by charges |
| Generation | Nether only: crystalline blobs hanging from ceilings/overhang undersides, all Nether biomes, much rarer in soul sand valleys (soul ceilings); part of hoglin-stable bastion remnants; bastion chest loot 3-6 at 22.8% |
| Renewable/trade | journeyman cleric sells 1 for 4 emeralds (always offered); wandering trader occasionally 1 for 2 emeralds; witches drop glowstone dust |
| Dust uses | brewing tier-II upgrade (and strength line), spectral arrow (4 dust + arrow), re-craft block |

Negatives to pin: not a beacon base block, not flammable, not
fuel, emits no redstone power itself, Fortune never exceeds 4
dust, breaking without Silk always loses material on average
(mean 3 dust back vs 4 to re-craft).

## 2. Current ZaCraftntion

- `builtin.rs:843` `GLOWSTONE` = state 20; def row
  `builtin.rs:1663`: opacity 15, emission 15, face occlusion ALL,
  RenderLayer::Opaque, FullCube, collision, hardness 0.3,
  ToolTag::None.
- Props arm `builtin.rs:3029`: blast 0.3, **map_color 18**,
  sound Glass, drop `zc:glowstone_dust`.
- `zc-items`: block item (`lib.rs:144`), dust material
  (`lib.rs:197`), loot arm 2 + bounded(3) dust uniform
  (`lib.rs:724`), recipe 4 dust -> glowstone inventory-legal
  (`lib.rs:1253`). No Silk/Fortune channel exists anywhere.
- Tile 25 (`zc-meshing/src/tiles.rs:62`), Faithful 32x/64x both
  bundled; emission fixture-tested (registry test asserts 15;
  lighting/meshing tests use it as the canonical emitter).
- Redstone: `is_redstone_conductor` (`zc-behavior/src/redstone.rs:47`)
  = full cube + collision + Opaque, with explicit exclusions for
  lamp/TNT/piston/command — glowstone not excluded, so it
  conducts. No `instrument` field on BlockProps (shared note-block
  gap); no redstone-lamp recipe despite lamp states existing.
- No Nether dimension/biomes/structures in terrain; no respawn
  anchor, crying obsidian, witch, cleric/trader trades, brewing,
  or spectral arrows. Survival source today: none (creative /
  `/give` only, since dust has no source either).

## 3. Gaps

1. **Map colour wrong (XS data)** — 18 -> 2 SAND, with a pin test
   (the basics-audit table already claimed "match" on other axes;
   map colour was not in that audit).
2. **Redstone transparency wrong (identity)** — Minecraft
   glowstone never relays power; ours strong/weak-powers
   neighbours like stone, so circuits built on it behave
   differently from vanilla intuition (same class as the lever
   over-broad power finding). Fix must not be a one-off exclusion
   list entry forever: the durable shape is an explicit
   conductor/transparent flag on BlockProps (glass, ice, leaves,
   glowstone, sea lantern, slabs/stairs tops are the known
   non-conductor full-ish cubes), with glowstone as a pin case.
   Diagonal wire cutting (up-through yes, down-through no) rides
   on wire connection shapes, deferred with that system.
3. **Silk/Fortune absent** — shared enchantment context; loot
   contract pinned above (Silk -> self, Fortune capped at 4,
   exact Fortune distribution [verify loot table] before coding).
4. **No survival source** — Nether ceiling blobs are the primary
   source and need dimension + Nether biomes + blob feature;
   bastion loot needs structures + chest BE. Do not fake with an
   overworld depth band. Renewable chain (witch dust, cleric/
   trader trades) waits on mobs/trading.
5. **Consumers absent** — respawn anchor (block + charge state +
   dispenser interaction + comparator analog), note-block pling
   (instrument field, shared), redstone-lamp recipe (XS: both
   ingredients exist today — land it), brewing/spectral arrow
   (item systems).
6. **Moving-piston light gap** — piston transit momentarily
   darkens glowstone in Minecraft; ours has no moving-block
   entity/state, so pushed glowstone keeps emitting (shared
   piston-transit deferral, recorded so it is not "fixed" by
   dimming the static row).
7. Explosion drop decay, beacon-beam blocking, pathfinding
   surface: shared systems; `spawn_surface`/sight opacity derive
   from the opaque row today and are consistent with Minecraft
   (suffocates, blocks beam) — pin, don't change.

## 4. Plan (dependency order)

1. XS data pass: map colour 2 + pin test; redstone-lamp recipe
   (glowstone + 4 redstone); assert emission/loot/recipe in one
   glowstone test so the row cannot silently drift again.
2. Conductor flag on BlockProps (`redstone_conductor: bool`,
   default from full-cube opaque, explicit false for glowstone/
   glass/ice/leaves/lamp family), `is_redstone_conductor` reads
   the flag; circuit pin tests: lever -> glowstone -> wire stays
   dark; wire on top of glowstone still supported and powered
   normally.
3. Enchantment wave: Silk self-drop, Fortune capped-4 dust with
   verified distribution.
4. Instrument field with note-block family (pling row for
   glowstone from the mapping table, never derived from sound).
5. Nether wave: dimension, ceiling blob feature (underside
   attachment, soul-valley rarity), bastion generation/loot;
   respawn anchor + dispenser charging + comparator output.
6. Mob/trade/brewing waves: witch dust, cleric/trader offers,
   brewing tier-II, spectral arrows.

Allocation: **0 new states, 0 new tiles, 0 new items** for parity
of the block itself; all remaining work is shared systems.

## 5. Owner questions

- `--` criteria: recommended held until map colour + conductor
  flag + lamp recipe land (all XS/S), not held for Nether/
  respawn-anchor systems — glowstone is the rare block whose
  identity is fully present in the row. Owner call.
- Conductor flag now (schema touch) vs exclusion-list entry
  beside lamp/TNT until the redstone emission-profile wave?
