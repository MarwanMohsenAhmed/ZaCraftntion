# end_stone — deep analysis and exact-parity plan

Status: studied; state 681 landed in wave 27.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "End Stone"
(accessed 2026-12-26), and the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

The static row is nearly exact: state 681, single state, hardness 3.0,
blast resistance 9.0, any-pickaxe harvest gate (`ToolTier::Wood` +
`requires_correct_tool`), opaque full cube, Stone sound, Faithful tile
216 in both packs, stack-64 block item, self-drop. One data error:
**map colour is 18 in tree, Minecraft is 2 SAND** (the pale-yellow
sand colour, same as sandstone family). Everything else missing is
consumer systems: the End dimension itself (the only natural source),
chorus flower planting (end stone is the only block chorus flowers
plant on), the `dragon_immune` tag, enderman non-pickup, sculk
replacement, the end-stone-bricks recipe, and the shared missing
note-block `instrument` field (bass drum). Allocation: **0 new states,
0 tiles, 0 items**; one XS data fix plus one recipe.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:end_stone`, block + item, stack 64 | data (item 436 in 26.1) |
| Block states | 1 (no properties) | data (`states: []`, min=max=9477 in 26.1; 9276 in 1.21.11) |
| Hardness | 3.0 | data + Wiki |
| Blast resistance | 9.0 (stone is 6; highest of any piston-movable block except ancient debris / netherite block) | data (`resistance`) + Wiki |
| Luminous | no (emission 0) | data |
| Light filtering | `filterLight = 15`, fully opaque | data |
| Collision / shape | full cube (`boundingBox: block`) | data |
| Tool | pickaxe, **any tier** (wooden harvests) | data `harvestTools` = all 7 pickaxes incl. copper; Wiki "obtained using any pickaxe" |
| Drops | itself with any pickaxe; nothing otherwise | data (`drops: [end_stone]`) + Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Map color | **2 SAND** | Wiki |
| Note-block instrument | Bass Drum | Wiki (stone-family default) |
| Sound type | `stone` | Wiki |
| Push reaction | NORMAL: pistons push/pull it (contrast obsidian) | Wiki blast note |
| Friction | default 0.6 | no special value |
| Redstone | opaque conductor like stone | general opaque-cube rules |
| Tags | `dragon_immune`, `mineable/pickaxe`, `sculk_replaceable` [verify full tag list] | Wiki |
| Renewable | yes, marginally: 16 blocks under the exit-portal edge are replaced on dragon respawn and on dragon death | Wiki |

### 1.2 Breaking times (JE)

General formula `ceil(h*30/speed)` harvestable, `ceil(h*100/speed)`
otherwise: wooden pickaxe (speed 2) 45 ticks, stone (4) 23, iron (6)
15, diamond (8) 12, golden (12) 8, hand 300 ticks no drop. Our mining
model reproduces these exactly; no per-block work needed.

### 1.3 Natural generation

- End dimension only: the entire solid ground of the main island and
  the outer islands (apart from generated structures) is end stone.
- End gateways generate a small end-stone landing island when an
  entity travels through and no valid landing exists [verify].
- The 16 blocks under the exit portal's edge regenerate on dragon
  respawn/kill — the only renewable trickle.
- No Overworld/Nether generation, no crafting source: survival access
  is gated entirely on reaching the End.

### 1.4 Uses and interactions (consumer systems)

- **Chorus flower support**: end stone is the *only* block chorus
  flowers can be planted on (plus chorus plant itself); growth works
  in any dimension regardless of light. End stone bricks do NOT
  substitute — pin this negative when chorus lands.
- **Dragon immunity**: `dragon_immune` tag — the ender dragon flies
  through it without destroying it. End stone bricks are NOT immune.
  Immunity must be an explicit tag set, never derived from blast
  resistance (blast 9 is unremarkable; obsidian analysis pinned the
  same lesson from the other direction).
- **Enderman**: cannot pick up end stone (not in `enderman_holdable`).
- **Sculk**: replaceable by sculk both in generation and from a sculk
  catalyst — the only block that is both sculk-replaceable and
  dragon-immune [verify tag name in 26.1].
- **Crafting**: 4 end stone (2x2, inventory-legal) -> 4 end stone
  bricks; stonecutter 1 -> 1 bricks/slab/stairs/wall variants.
- **Beacon base**: NOT valid — explicit negative, same class as
  lapis/obsidian.
- **Spawning**: endermen spawn on it at high rates in the End; no
  special spawn-surface property beyond the generic opaque rule.

## 2. Current ZaCraftntion behaviour

- `crates/zc-registry/src/builtin.rs:351` `END_STONE = 681`,
  `opaque_cube("zc:end_stone", 3.0, ToolTag::Pickaxe)` (line 2449).
- Props arm shared with `end_stone_bricks` (line 3119): blast 9.0,
  **map_color 18 (wrong, should be 2)**, Stone sound,
  `ToolTier::Wood`, `requires_correct_tool = true`. The shared arm is
  otherwise correct for both blocks — bricks share hardness/blast/
  gate — but note bricks' map colour should be checked separately
  when that block is analysed; do not assume the shared 18 is right
  for either.
- `crates/zc-meshing/src/tiles.rs:452` tile 216 `end_stone`, all
  faces; Faithful 32x and 64x tiles present, `pack.toml` rows in both
  packs, `resource_pack.rs` TILE_NAMES row present.
- `crates/zc-items/src/lib.rs:435` stack-64 block item; self-drop via
  schema default. **No recipe** for end stone bricks exists yet
  (grep: only the item row).
- No End dimension, no chorus plant/flower, no dragon, no enderman,
  no sculk, no `instrument` field, no tag system: every consumer in
  §1.4 is absent, so today the block is creative/`/give`-only — which
  accidentally matches Minecraft's gating (unobtainable before the
  End) but for the wrong reason.
- Zero tests name end stone; the map-colour error passed silently
  (same class as the wool map-colour errors caught in wave 25).

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Map colour 18 vs Minecraft 2 SAND | XS data | zc-registry props arm |
| 2 | No 4 end stone -> 4 end stone bricks recipe (inventory-legal 2x2) | XS | zc-items |
| 3 | No End dimension / generation — no survival source | system | dimensions + terrain |
| 4 | No chorus flower/plant; sole-support identity unexpressed | system | chorus wave |
| 5 | No `dragon_immune` tag (explicit set, not blast-derived) | system | tags + dragon |
| 6 | No enderman pickup exclusion / sculk replacement | system | mobs / sculk |
| 7 | No note-block `instrument` field (bass drum) | shared | BlockProps |
| 8 | No pin tests (gate, blast, map, drop) | XS | zc-registry/zc-items |

## 4. Plan (dependency order)

1. **XS data pass** (next registry commit): map_color 18 -> 2 for
   `zc:end_stone` only — split the shared arm or set bricks' colour
   from its own analysis first; add the bricks recipe
   (`needs_table: false`, 2x2); pin tests for gate/blast/map/drop.
2. **Tag system**: when tags land, `dragon_immune` +
   `sculk_replaceable` + `mineable/pickaxe` rows; negative pins:
   bricks not dragon-immune, not chorus support, not beacon base,
   not enderman-holdable.
3. **Chorus wave**: support predicate = end stone or chorus plant
   exactly; placement refusal elsewhere (shared support-gate seam).
4. **End dimension**: island generation from end stone, exit portal
   regeneration of the 16 edge blocks, gateway landing islands,
   enderman spawn rates. This is what makes the block survival-real.
5. **Instrument field**: bass drum via the shared `BlockProps`
   instrument mapping (note-block wave), never derived from sound.

## 5. `--` criteria

Hold `--` until at least the XS pass (map colour + recipe + pins)
lands; full `--` reasonably waits for a survival source (End
dimension) or an owner decision that creative-only cube parity counts,
consistent with the obsidian/bedrock precedent of holding `--` while
identity consumers are absent.

## 6. Uncertainties

- Full 26.1 tag list for end stone beyond `dragon_immune` [verify
  against Mojang data generator when tags are pulled].
- Gateway landing-island generation conditions [verify].
- End stone bricks map colour (shared arm currently 18) — separate
  block, separate analysis; flagged here only because the arm is
  shared.
