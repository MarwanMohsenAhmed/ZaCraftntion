# netherrack — deep analysis and exact-parity plan

Status: studied; state 674 landed in wave 26.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Netherrack" (accessed 2026-12-26), and the current ZaCraftntion
code cited inline.

## 0. Verdict in one paragraph

The static row is mostly right — one stateless opaque cube,
hardness/blast 0.4/0.4, Faithful tile 206 in both packs, stack-64
self-drop item — but two data values are wrong and the block's
identity is absent. Map colour is 28 COLOR_RED in tree vs
Minecraft **35 NETHER**, and there is no harvest gate, so bare
hands currently mine it and get the drop where Minecraft requires
any pickaxe (hand break drops nothing). The defining behaviour —
fire lit on top burns forever (`#infiniburn_overworld` /
`#infiniburn_nether` family), rain-proof, without consuming the
block — cannot exist until the fire engine lands, and neither can
its survival source: there is no Nether dimension, no nylium, no
ruined portals. Smelting into a nether brick item and bone-meal
conversion to adjacent nylium are also absent. Allocation for the
data fixes: **0 new states, 0 tiles, 0 items**.

## 1. Minecraft spec

### 1.1 Identity and static properties

- One block, no properties: dump-verified identical in 26.1
  (block id 285, single state 6997) and 1.21.11 (id 284, state
  6796). `states: []`, bounding box `block`, filterLight 15,
  emitLight 0, not transparent.
- Hardness **0.4**, blast resistance **0.4** — one of the softest
  stone-like blocks; explosions shred it, it is never a defensive
  wall (ghast fireballs destroy it).
- Tool: pickaxe, **any tier** (dump `harvestTools` lists all seven
  pickaxes incl. copper/netherite). Without a pickaxe it breaks
  slower and **drops nothing**. Break times: hand 2 s (no drop),
  wooden 0.3 s, stone/copper 0.15 s, iron/diamond/netherite 0.1 s,
  golden 0.05 s.
- Drops itself when mined with a pickaxe. Also the non-Silk drop
  of crimson/warped nylium.
- Map colour **35 NETHER**. Note-block instrument **bass drum**.
- Sound type is the dedicated **Netherrack** group (distinct
  break/step/place/hit/fall set, softer than stone).
- Flammable: **no**; catches fire from lava: **no**. But fire on
  its top face burns indefinitely (see §1.2). This is the
  catch-but-never-burn / infiniburn encoding, not flammability
  odds.
- Piston: normal movable block. Not a redstone conductor special
  case beyond being a full opaque cube.
- Texture randomly rotates by position in vanilla (model variant
  rotation since 1.8) — cosmetic, position-hashed.
- Stack 64. Not renewable in Java (Bedrock portal generation
  makes it renewable there — not our target).

### 1.2 Fire identity (infiniburn)

- Fire placed/lit on top of netherrack never goes out on its own
  and is **not extinguished by rain**; the netherrack is never
  consumed. Extinguish only by player action (punch), water, or
  block placement/explosion.
- The fire itself is ordinary fire: it spreads to adjacent
  flammable blocks. Netherrack is in the infiniburn block tags
  (with magma block, soul sand, soul soil for soul fire).
- Bed explosions in the Nether leave fires that persist on
  netherrack — a consequence, not a separate rule.

### 1.3 Sources, generation, conversions

- Main terrain block of the Nether: floors, walls, ceilings in
  nearly all biomes (soul sand valley partially excepted), with
  embedded lava pockets, nether quartz/gold ore, ancient debris,
  glowstone, and nylium cover in crimson/warped forests.
- Overworld: blobs under ruined portals; bastion remnant
  bridges/treasure rooms in the Nether.
- Crimson/warped nylium reverts to netherrack when covered by a
  solid opaque block directly above or by snow; mined without
  Silk Touch it drops netherrack.
- Bone meal used on netherrack adjacent to crimson/warped nylium
  converts it to that nylium (spread mechanic).
- Smelting netherrack in a furnace yields a **nether brick**
  (item); 4 nether bricks craft nether bricks (block, already
  landed state 680). Stonecutter does not cut netherrack.
- Piglins/hoglins spawn on it in their biomes (spawn-surface
  consumer); nether wart does not grow on it (soul sand only).

## 2. Current ZaCraftntion behaviour

- State **674** (`builtin::NETHERRACK`), `opaque_cube("zc:netherrack",
  0.4, ToolTag::Pickaxe)` in `crates/zc-registry/src/builtin.rs`.
- Props arm: blast 0.4, map colour **28**, sound `Stone`. No
  `tool_tier` / `requires_correct_tool` — pickaxe is speed-only,
  so **hand mining drops the block** (wrong).
- Tile 206 (`zc-meshing`), Faithful 32x/64x `netherrack.png`
  bundled, all faces same tile. No position-random rotation.
- Item row `block_item("zc:netherrack", NETHERRACK)` in
  `zc-items`; schema self-drop.
- No fire engine, no infiniburn tag/field, no Nether dimension or
  terrain, no nylium blocks, no furnace/smelting, no bone-meal
  use-on-block, no `instrument` field on `BlockProps`, no
  dedicated Netherrack `SoundGroup`.
- Survival-unobtainable today (creative/give only) because its
  only sources are dimension/structures that do not exist.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Map colour | 35 NETHER | 28 COLOR_RED | data bug, XS |
| Harvest gate | any pickaxe required, hand = no drop | hand drops | data bug, XS |
| Sound | dedicated Netherrack group | Stone | XS (enum + arm) |
| Infiniburn fire | top fire permanent, rain-proof | no fire engine | identity, system |
| Source | Nether terrain, ruined portals, bastions | none; creative only | system |
| Nylium loop | revert under cover/snow, non-Silk drop, bone-meal spread | nylium absent | family |
| Smelting | → nether brick item | no furnace, no brick item | system |
| Instrument | bass drum | no field (shared) | shared |
| Texture rotation | position-random | fixed | cosmetic |
| Spawn surface | piglin/hoglin biomes | generic opaque | deferred w/ mobs |

## 4. Plan (dependency-ordered)

1. **XS data pass (next registry commit):** map colour 28 → 35;
   add `tool_tier = Wood` + `requires_correct_tool = true` (any
   pickaxe harvests, matching the stone-bricks arm pattern);
   pin tests: hand break drops nothing, wooden pickaxe drops,
   map colour 35.
2. **Sound:** add `SoundGroup::Netherrack` and arm it (audio
   samples themselves wait for the audio system; the identity
   slot should not silently stay Stone).
3. **Fire engine wave:** encode infiniburn as an explicit tag/set
   on props (never derived from flammability odds — netherrack is
   0/0 catch-never-burn); fire tick checks support membership
   before ageing/rain death. Soul sand/soil/magma join the same
   set with soul-fire branching. See `fire.md`.
4. **Furnace wave:** smelting row netherrack → nether brick item
   (new item), 4 bricks → nether bricks recipe; XP 0.1
   `[verify]` against the smelting table when pulled.
5. **Nylium family:** crimson/warped nylium with cover-revert,
   non-Silk netherrack drop, bone-meal spread onto adjacent
   netherrack (needs use-on-block seam).
6. **Dimension/terrain:** Nether generation (netherrack base,
   lava seas/pockets, biomes) and ruined-portal blobs; spawn
   rules with piglin/hoglin.
7. **Cosmetic:** position-hashed texture rotation in mesher if
   the UV-rotation work for logs/rails makes it cheap; never a
   state split.

## 5. Architecture blockers

- Fire engine + infiniburn encoding (shared with soul sand,
  magma block; `fire.md` §3).
- Dimensions/Nether terrain and structures (ruined portals,
  bastions) — survival source.
- Furnace/block-entity store for the smelting route.
- Use-on-block seam for bone meal (shared with door/bed/hoe).
- `BlockProps.instrument` field (shared, note block).

## 6. Owner questions / uncertainty

- `--` criteria: recommend holding until infiniburn fire + a
  survival source exist; the XS data pass alone makes the row
  exact but not the block.
- Smelting XP value and exact infiniburn tag membership per
  dimension flagged `[verify]` against Mojang data before the
  fire/furnace waves; nothing above invents constants beyond
  Wiki/dump values.
- Position-random texture rotation: worth mesher support, or
  skip as cosmetic? (Recommend: only if UV rotation lands for
  logs/rails anyway.)
