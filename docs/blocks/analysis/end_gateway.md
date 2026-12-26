# end_gateway — deep analysis and exact-parity plan

Status: studied; **absent entirely** from ZaCraftntion (no state, item,
tile, block entity, behaviour, or generation; `grep -rn end_gateway
crates/` returns nothing — only the BLOCK-LIST entry and passing
mentions in `bedrock.md` / `end_stone.md` / `end_portal.md`). Java
Edition is the target unless stated. No ids are claimed here;
allocation is the parent's to serialise.

Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"End Gateway (block)" and "End Gateway" (feature) (accessed
2026-12-26), Faithful sparse clones `~/workspace/faithful-ref/f32|f64`,
the sibling `end_portal.md` analysis, and the current ZaCraftntion
code cited inline.

## 0. Verdict in one paragraph

The second starfield block, and the first one whose identity is a
**block entity**, not a row: **1 state, no properties, no item, no
conventional texture** — hardness −1, blast 3,600,000, emission 15,
filterLight **1** (not the end portal's 0), map 29 COLOR_BLACK, stone
sound, push BLOCK, no drop, no collision — wrapped around a BE
holding `exit_portal` (int[3], optional), `ExactTeleport` (bool), and
`Age` (long), which drives an intradimensional teleport with a
40-tick lockout, a 200-tick magenta creation beam, a 40-tick purple
teleport beam repeated every 2400 ticks, and first-use generation of
a linked outer-islands gateway 768–1280 blocks away. Unlike
`end_portal` it never changes dimension, so it does not need the
dimension system — but it needs the End itself (central island,
outer islands, dragon-death spawning), the BE store + per-tick active
set, the entity-contact seam, and the shared starfield/beam render
path, none of which exist. Landing the row alone would be invisible
glowing air inside a bedrock octahedron that teleports nothing — the
visible-fake class. Allocation when it lands: **1 state, 0 items,
0 atlas tiles, 1 BE type**, as part of the End wave after
`end_portal`, not before it.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:end_gateway`, **block only — no item form in Java** (cannot be `/give`n or pick-blocked; Bedrock item is an add-on/bug artefact) | data (absent from 26.1 `items.json`) + Wiki |
| Block states | **1**, no properties | data (block 667, state 14816 in 26.1; block 665, state 14614 in 1.21.11; identical both versions) |
| Hardness | **−1** (unbreakable in Survival/Adventure; Creative break works, does not cascade) | data + Wiki |
| Blast resistance | **3,600,000** (explosion-proof) | data + Wiki |
| Diggable / tool / drop | no / none / **no drop ever** | data (`diggable: false`, `drops: []`) |
| Luminous | **emission 15** (brightest in game) | data `emitLight: 15` + Wiki |
| Light filtering | `filterLight = 1`, Wiki "Transparent: No" — attenuates light by 1 while emitting 15 | data + Wiki |
| Collision | **none** (`boundingBox: "empty"`); entities pass through, no suffocation | data |
| Outline / render shape | full-cube starfield volume (contrast end portal's 3/4-height plane) [verify exact outline] | Wiki |
| Map colour | **29 COLOR_BLACK** | Wiki |
| Note-block instrument | Default (Harp) | Wiki (no `instrument` field here yet — shared gap) |
| Sound type | `stone` break/place/hit (Mojang-confirmed not-a-bug, unlike nether portal's glass); unique `block.end_gateway.spawn` on central-island spawn | Wiki |
| Push reaction | **BLOCK**: pistons can neither push nor pull it | Wiki |
| Flammable / catches from lava | no / no | Wiki |
| Block tags | `dragon_immune`, `portals`, `wither_immune`, `invalid_spawn_inside` | Wiki |
| Renewable | **No** (finite: 20 central + generated returns) | Wiki |
| Friction | default 0.6 (moot — no collision) | no special value |

Clone traps to pin before any code: (a) **filterLight 1, not 0** —
copying the `end_portal` row verbatim gets the light wrong; the two
starfield blocks differ here and in geometry (cube vs plane);
(b) blast 3,600,000, not the nether portal's 0; (c) stone sound, not
glass; (d) **no item row** — the dump's `stackSize: 64` is generic
boilerplate, and adding a `zc:end_gateway` item so `/give` resolves
would be *wrong* in Java; (e) map 29 black, not nether portal's 0
NONE; (f) not renewable, unlike end_portal's regenerable 3×3;
(g) Bedrock behaviour (solid outside the End, teleports to (0,0,0))
is a different game — Java only.

### 1.2 Block entity — the identity lives here

Every gateway block carries a BE (`minecraft:end_gateway`) with:

- **`exit_portal`** (int array [x, y, z], optional): destination.
  Absent ⇒ first entity through triggers linked-gateway generation
  (§1.4) and the field is set to the generated gateway's position,
  permanently. Naturally generated outer-islands return gateways
  (`end_gateway_return`) have it preset to the End platform location
  with `ExactTeleport: true`; the linked outer gateway generated from
  a central gateway points back at the central gateway.
- **`ExactTeleport`** (bool, default false, stored only if true):
  true ⇒ entity lands exactly at `exit_portal`; false ⇒ the
  safe-landing search (§1.3) runs around it.
- **`Age`** (long, ticks): drives beam rendering; negative values
  delay beams arbitrarily (command-editable quirk, §1.5).
- Runtime-only `teleportCooldown` (not persisted [verify]): 40 ticks
  after any teleport — and during the periodic attention beam — no
  further entity can teleport.

Custom teleporters are a supported Java feature via `/setblock …
minecraft:end_gateway{Age:180,ExactTeleport:1,exit_portal:[I;1,2,3]}`.
A gateway created outside the End **without** `exit_portal` does not
teleport but still fires its beam on entry; with `exit_portal` set it
teleports intradimensionally in any dimension [verify Nether/Overworld
exactness]. Removing the block discards the BE (`exit_portal` "is not
preserved when removed").

### 1.3 Teleport behaviour (identity)

- **Instant on contact**, any entity whose bounding box touches the
  block, passengers included (player in boat, shulker in minecart);
  no wind-up. Entry routes in survival are ender pearl, elytra flight,
  sprint-swim channel, or crawling, because the 12-bedrock octahedron
  blocks walking in.
- **Lockout:** after a teleport the gateway refuses further teleports
  for **40 ticks** (the purple-beam duration); the same lockout
  applies during the periodic beam (§1.5) — a documented bug kept as
  behaviour. One entity per window, effectively.
- **Safe-landing search** (when `ExactTeleport` is false): scan an
  **11×11** column area (±5) around the destination gateway from
  Y=255 downward, northwest corner first, Z-major, skipping columns
  above/below/adjacent (incl. diagonals) to the gateway block, for a
  full non-bedrock block to land on; if none exists at any height,
  land exactly 2 blocks above the gateway block. Partial blocks
  (slabs) do not count in Java.
- **Exact mode** skips the search: entity placed at the stored
  coordinates as-is (return gateways → End platform, which does
  **not** regenerate from gateway arrival, unlike end_portal arrival).
- Velocity/fall-distance handling on gateway teleport [verify —
  end_portal preserves both; gateway likely zeroes or preserves,
  pin before implementing]. Portal-cooldown on the entity after
  travel [verify — intradimensional, likely none].
- Advancement "Remote Getaway" fires on entering a gateway — a
  consumer, not block behaviour.

### 1.4 Generation — structure and first-use linking

- **Structure:** 1 gateway block inside a vaguely octahedral shell of
  **12 bedrock** blocks. No other materials.
- **Central ring:** each ender-dragon defeat spawns one gateway
  around the central island, up to **20**, at Y=75, radius 96 from
  (0,0), positions `x=⌊96·cos(2πk/20)⌋, z=⌊96·sin(2πk/20)⌋` (k=1..20,
  table on Wiki; note the −1 offsets at k=6,11), spawn order
  seed-dependent. No regeneration after the 20th. Spawn plays
  `block.end_gateway.spawn` + magenta beam.
- **First-use linking** (central gateway, `exit_portal` unset): draw
  a 1024-block line from (0,0) through the gateway's northwest
  corner; shorten by 16-block steps (min 768) while the end chunk has
  blocks above Y=15, then lengthen by 16 (max 1280) until a chunk
  with such blocks is found; scan that chunk for end stone at/above
  Y=30 with two non-full blocks above — found ⇒ south-east corner
  selected, else generate a small end-stone island at Y=75; move to
  highest full block within ±16 XZ (north/west tie-break); generate
  the linked gateway structure **10 blocks above** that position;
  store its position in the central gateway's `exit_portal` forever,
  and the outer gateway's exit back at the central one.
- **Return gateways:** scattered naturally in End Highlands
  (`end_gateway_return`), preset `exit_portal` = End platform,
  `ExactTeleport: true`; using one never creates a central gateway.
- No crafting, loot, trade, or hand placement. Survival source is
  exactly dragon defeats + worldgen; command placement via
  `/setblock`/`/fill` only.

### 1.5 Beams and rendering

- **Creation beam:** magenta, vertical through the block, Y≈0→256,
  **200 ticks** fade in/out, on generation or command placement.
- **Teleport/attention beam:** purple, ±50 blocks, **40 ticks**, on
  entity entry and automatically every **2400 ticks** (2 minutes) —
  older sources say 3600; current Wiki says 2400 [verify against
  target version]. Visible from ~255 blocks at render distance 16.
  Stained glass over it does **not** recolour it (contrast beacon).
- Beams cannot be disabled except by negative-`Age` editing.
- **Starfield:** one of two starfield blocks (with `end_portal`): no
  conventional block/entity texture; layered duplicated starfield
  with view parallax, here filling the full cube. Faithful clones
  confirm the negative: no `end_gateway.png` (nor `end_portal.png`)
  in f32 or f64 `textures/block/` — there is no tile to copy, and a
  static star tile would be a labelled approximation, not parity.
  Beam textures are separate from the beacon beam texture [verify
  Faithful entity-texture availability — clones are block-only].
- Endermen can hold the block and it renders in their hands (Java) —
  renderer consumer.

## 2. Current ZaCraftntion behaviour

- **Absent.** No state in `BUILTIN_DEFS`
  (`crates/zc-registry/src/builtin.rs`), no item row (correctly — see
  trap (d), but for the wrong reason: the block itself is missing),
  no behaviour module, no generation. Sibling `end_portal` and
  `end_portal_frame` likewise absent (studied, held).
- **No block-entity store at all.** `grep -rn block_entity crates/`
  returns nothing; `zc-save` v1 has no BE/dimension/player section;
  there is no per-tick active-BE set, so `Age` ticking, the 40-tick
  cooldown, and the 2400-tick attention beam have no host. This is
  the same store dispenser/chest/furnace/sign/banner/shulker/
  spawner/campfire/sculk all wait on — gateway is a small, clean
  customer (3 fields) but not a proving case worth jumping the queue
  for.
- **No End dimension.** One `World` (`crates/zc-world/src/world.rs`),
  height −64..191 (gateway Y=75 and beam to 256 exceed/ignore it),
  no central/outer islands, no dragon, no End platform, no ender
  pearl/elytra entry routes. `/tp` exists
  (`crates/zc-commands/src/exec.rs` `CommandEffect::Teleport`) but is
  same-world, coordinate-based, player-targeted — the gateway's
  generic-entity, BE-driven, search-landing semantics ride on none
  of it for free.
- **No entity-contact seam.** Behaviour cannot see entities; nothing
  scans entity AABBs against gateway cells per tick. Same missing
  seam as pressure plates, tripwire, big dripleaf, end_portal.
- **No special-render path.** Meshing is tile-atlas only; no
  starfield shader, no beam renderer, no view parallax.
  `BlockShape::Empty` exists (air/fluids,
  `crates/zc-registry/src/lib.rs`) and gives correct collision, but
  Empty + emission 15 + no tile renders as invisible glowing air —
  precisely the fake to avoid shipping unlabelled. Opacity 1 is
  expressible in the lighting row today.
- **What exists as precedent:** bedrock's static row (hardness −1,
  blast 3,600,000, `PushReaction::Block`, `drop: None`) is the exact
  props template minus emission/opacity/map/sound; `spawn_surface:
  false` covers `invalid_spawn_inside`'s local meaning; piston
  push/pull honours `PushReaction::Block`; scheduled-tick queue
  exists but is the wrong host for a continuous Age/cooldown ticker.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent: 1 state / props row (emission 15, opacity **1**, map 29, stone sound, push Block, drop None, spawn_surface false) | — | nothing; row landable today but see verdict |
| 2 | BE store + save section + per-tick active set (`exit_portal`, `ExactTeleport`, `Age`, cooldown) | identity | shared BE architecture (containers/signs/etc.) |
| 3 | Entity-contact teleport + 40-tick lockout | identity | entity-contact seam |
| 4 | Safe-landing search (11×11, Y-descending, full non-bedrock) + exact mode | identity | teleport logic; full-block predicate |
| 5 | Starfield cube render | visual identity | special-render/shader path; shared with end_portal |
| 6 | Beams (magenta 200t creation, purple 40t teleport/2400t attention, ±50 / 0–256) | visual identity | beam renderer + Age ticker |
| 7 | End dimension: central/outer islands, platform, dragon-death ring (20 @ r96 Y75) | survival source | dimension system, End terrain, dragon |
| 8 | First-use linking (1024→768/1280 line, chunk scan, island fallback, +10 structure) | identity | End terrain/chunk queries, structure placement |
| 9 | Return gateways in End Highlands (preset exact exit) | generation | End biomes/worldgen |
| 10 | Command NBT placement (`{Age,ExactTeleport,exit_portal}`) | parity detail | `/setblock` BE-data parsing |
| 11 | Entry routes (ender pearl, elytra, crawl/swim) | usability | projectile/flight/movement systems |
| 12 | `instrument` harp (default), spawn sound, advancement, enderman-held render | data/detail | shared fields, audio, advancements, enderman |

## 4. Dependency-ordered plan

1. **BE foundation (shared):** BE store keyed by position, save v2
   tagged BE section, per-tick active-BE set in the composition
   root. Gateway BE is 3 fields + runtime cooldown; land it with
   whichever BE customer goes first, not as a solo wave.
2. **Entity-contact seam:** per-tick AABB-vs-cell scan emitting
   contact intents; end_portal (instant, stateless) as proving case,
   gateway adds cooldown state on top.
3. **Row:** 1 state, `BlockShape::Empty` collision, props blast
   3,600,000 / map 29 / stone sound / push Block / drop None /
   spawn_surface false / flammability 0, emission 15, **opacity 1**,
   hardness −1, **no item row** (pin a test that `/give end_gateway`
   does *not* resolve, matching Java). Pin every clone trap in §1.1.
4. **Teleport logic in `zc-behavior`/composition root:** contact +
   cooldown 40 → destination from BE; exact mode direct; safe mode
   11×11 Y-descending search with adjacency exclusion and
   2-above fallback; unset exit outside End = beam only, no
   teleport; passengers travel with vehicle.
5. **Starfield + beams:** special-render flag, WGSL layered
   starfield filling the cube (share pass with end_portal's plane),
   beam renderer driven by Age/cooldown (magenta 200t, purple 40t,
   attention every 2400t, lockout during attention beam).
6. **End wave:** dimension + terrain + platform + dragon; central
   ring spawn on dragon death (20 positions, seed order);
   first-use linking algorithm; Highlands return gateways;
   12-bedrock structure template shared by all three.
7. **Pins:** contact teleports same tick; second entity refused
   inside 40t; attention beam also locks out; exact vs safe landing
   (slab refused, bedrock refused, empty ⇒ +2); unset-exit beam-only
   outside End; piston push/pull refused; Creative break discards
   BE; emission 15 with opacity 1; `/give` does not resolve.

## 5. Owner questions

- Land the inert row early (invisible glowing air, or labelled
  static star tile) for Creative building, or hold until BE +
  contact + starfield land together? (Recommendation: hold — same
  call as end_portal/frame/nether portal; the row is XS whenever
  the wave comes, and without the BE it is not even a teleporter
  shell.)
- Custom-teleporter support (`/setblock` with BE data) in scope for
  the first landing, or survival gateways only? It is nearly free
  once the BE exists and is the only way to test the block before
  the End exists.
- `--` criteria: recommended held until contact teleport + lockout +
  both landing modes + starfield/beams + at least central-ring
  generation land; first-use linking exactness and advancement as
  named deferrals if needed.
- Queue order: gateway strictly after end_portal (needs the End to
  exist), but its BE is simpler than containers — use it as a BE
  proving case in an Overworld custom-teleporter form, or keep BE
  proving to dispenser/chest?

## 6. Uncertainties flagged, not invented

Attention-beam interval 2400 vs older 3600 ticks, velocity/
fall-distance and entity portal-cooldown on gateway teleport,
runtime-only vs persisted cooldown, exact outline shape, beam
texture sourcing under Faithful licence (entity textures absent from
clones), and unset-exit behaviour in Nether/Overworld with exit set
are marked `[verify]` above against Mojang data/decompiled behaviour
before implementation.
