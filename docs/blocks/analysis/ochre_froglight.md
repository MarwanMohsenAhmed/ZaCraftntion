# ochre_froglight — deep analysis and exact-parity plan

Status: absent entirely (no states, item, tiles, or behaviour;
`grep froglight crates/` is empty). BLOCK-LIST line 1169,
unmarked. No ids claimed here.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json`/`items.json` (local `~/workspace/minecraft-data-ref/`),
Minecraft Wiki "Froglight" (accessed 2026-12-26), current code
cited inline.

## 0. Verdict

Ochre froglight is the temperate member of a three-block family
(ochre / verdant / pearlescent) and the cheapest maximum-light
cube in the game to register — but it is **not** a sea-lantern
clone, and landing it as one repeats three known traps at once.
Dump-verified identical in 26.1 (block 1150, states
29582–29584, item 1421) and 1.21.11 (block 1148, states
29380–29382, item 1420): **3 states** (`axis` x/y/z, default y),
hardness/blast **0.3/0.3**, emission **15**, filterLight 15,
opaque full cube, stack 64, self-drop. The differences from the
landed emissive cubes: (1) it is **axis-oriented** like a log or
basalt — top tile on the two axis faces, side tile elsewhere,
axis chosen from the clicked face at placement; (2) **no tool is
fastest and there is no harvest gate** — any tool or bare hand
drops it (sea lantern/shroomlight rows carry pickaxe/hoe speed
classes via `emissive_cube`); (3) its only survival source is
biological — a **temperate frog eating a tiny magma cube** — so
until frogs, magma cubes, and the Nether exist it is
creative-only, and no recipe may be invented. Allocation for the
family: **9 states / 3 items / 6 tiles** (top+side per colour);
ochre alone 3/1/2. Both Faithful tiles verified single-frame in
f32 (32×32) and f64 (64×64) clones, not bundled.

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | 3 (`axis` x/y/z, default y; dump 26.1 block 1150, states 29582–29584) |
| Hardness/blast | 0.3/0.3 (sea-lantern class, not glowstone 0.3/0.3-with-dust-loot) |
| Tool | **any tool** — no fastest class, no harvest gate; hand drops it |
| Drops | itself, always, every axis; Silk/Fortune irrelevant |
| Emission | **15** (maximum), constant, all axes, works underwater |
| Light blocking | filterLight 15, not transparent |
| Map colour | **2 SAND** (verdant 61 GLOW_LICHEN, pearlescent 20 COLOR_PINK — per-colour, never one family value) |
| Sound | dedicated `froglight` sound type [verify exact group name] |
| Instrument | default **harp** under a note block |
| Orientation | pillar: axis from clicked face (top/bottom click → y, east/west face → x, north/south face → z); top tile on axis faces, side tile on the other four; side texture runs along the axis, so x/z forms need UV rotation, not just tile swap |
| Redstone | **conductor** (opaque full cube) — shroomlight class, not glowstone; emits no power itself |
| Melting | melts snow layers within taxicab 3, ice within taxicab 4 (generic light-15 behaviour, shared with glowstone/sea lantern — verify our melt consumer exists before claiming) |
| Crafting | none, either direction |
| Source | temperate (orange) frog eats a **tiny** (smallest) magma cube → 1 ochre froglight item drops where the cube stood. Warm frog → pearlescent, cold frog → verdant. Frog variant is set by the biome the tadpole matures in |
| Renewable | yes, via frog breeding (slimeballs) + magma-cube splitting; the standard farm pairs frogs with a magma-cube spawner/basalt delta |
| Other physics | full cube, suffocates, mob spawn surface, piston-pushable (Normal), blocks beacon beam, not a beacon base |

Negatives to pin: not flammable and does not catch fire from
lava [verify against fire table]; not fuel; no compost value
(organic look notwithstanding — unlike shroomlight's 65%);
larger magma cubes never yield froglight (frog only targets the
tiny size); slime eating yields slimeball, not froglight; the
colour is decided by the **frog**, never by biome at eat-time or
by the cube; no generation anywhere in the world — a placed
froglight in terrain generation would be invented content.

## 2. Current ZaCraftntion

- Absent: no `zc:ochre_froglight` key, item row, tile, or props
  arm. The two nearest landed rows are both wrong templates:
  `emissive_cube("zc:sea_lantern", 0.3, 15)`
  (`builtin.rs:3013`) matches hardness/emission/opacity but is a
  single state with hardcoded `ToolTag::Pickaxe`
  (`emissive_cube`, cf. shroomlight analysis) and one tile on all
  faces; `emissive_cube("zc:shroomlight", 1.0, 15)`
  (`builtin.rs:3008`) is the wrong hardness and hoe class.
- Axis machinery exists only for logs: `builtin::log_family_state`
  + clicked-face axis in `zc-sim/src/interaction.rs:119-127`,
  and log end/side tile selection in
  `zc-meshing/src/tiles.rs:1090-1098`. The other pillar blocks
  already landed — basalt, polished basalt, quartz pillar,
  purpur pillar — are single-state `opaque_cube` rows
  (`builtin.rs:2868, 2871, 2980, 3066`) with top/side tiles but
  **no axis states and no placement orientation**: the pillar
  family is systematically under-allocated, and froglight would
  be the fifth member. Landing froglight with 3 states while
  basalt keeps 1 is correct per-block but should be a conscious
  family decision (see owner questions), because append-only ids
  make the basalt retrofit a second allocation later either way.
- Mesher UV rotation is absent (known blocker: glazed
  terracotta, lying logs): an x/z froglight can swap which faces
  get the top tile via the log pattern, but the side tile's
  stripe direction will be wrong on two of four side faces
  without rotation. Interim must be named, not silent.
- Redstone conduction derives from full-cube + Opaque
  (`zc-behavior/src/redstone.rs:49`), so a correct row conducts
  — accidentally exact, same as shroomlight; pin it so the
  glowstone conductor fix cannot regress it.
- Absent entirely: frogs (all variants), tadpoles, magma cubes
  (any size, splitting included), slimeballs as frog food,
  Nether dimension/biomes/spawners, biome-temperature frog
  variant assignment, `instrument` field, dedicated sound group.
  Zero tests name froglight. The melt-snow/ice consumer's status
  is shared with every light-15 block and not froglight-specific.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | No states/item/tiles/props row at all | H — block missing | XS: 3 states (family 9), 2 tiles (family 6), item, props arm (blast 0.3, map 2, no gate, self-drop) |
| 2 | `emissive_cube` hardcodes Pickaxe; froglight is any-tool/no-gate | M — wrong speed class if cloned | XS: parametrise tool or add no-tool emissive variant (shared with shroomlight fix) |
| 3 | Axis placement: only log family reads clicked face | M — x/z forms unreachable | S: generalise pillar placement arm (froglight + basalt/pillars share) |
| 4 | Side-tile UV rotation absent for x/z axes | S — stripe direction wrong on 2 faces | shared mesher UV-rotation wave; named interim |
| 5 | Map colour per colour (2/61/20), not family-uniform | S — clone trap | XS data + pin test |
| 6 | No survival source: frog + tiny magma cube + Nether all absent | H — creative-only | L, shared mob/Nether waves |
| 7 | Sound group + harp instrument unrepresentable | S | XS data when fields land |
| 8 | Conductor correctness derived, not pinned | M | pin test now |

## 4. Plan (dependency order)

1. **XS registration** (`zc-registry`, `zc-meshing`,
   `zc-items`): allocate the family together — 9 states
   (3 colours × axis x/y/z, default y = item/default state),
   6 Faithful tiles copied into both packs, 3 block items
   stack 64, props arms with blast 0.3, per-colour map
   (2/61/20), no harvest gate, self-drop, emission 15,
   opacity 15. Tool = none/any (fix `emissive_cube` tool
   parametrisation in the same commit; do not ship pickaxe).
   Pin tests: emission, hand-drop every axis, map colours,
   redstone conduction through froglight, no recipe resolves.
   Label creative-only in the commit/report — registration-first
   per Marwan's 2026-12-26 decision, source deferred not faked.
2. **Pillar placement generalisation** (`zc-sim`): clicked-face
   axis arm shared by froglight and, when retrofitted,
   basalt/polished basalt/quartz pillar/purpur pillar/hay/bone;
   tile selection follows the log end/side pattern in
   `tiles.rs`. UV rotation for side stripes rides the shared
   mesher wave; until then x/z side orientation is a named
   visual interim.
3. **Source chain** (shared waves, in order): magma cube mob
   with size/splitting → frog mob with variant-by-maturation-
   biome + tongue-eat tiny magma cube/slime → froglight drop
   keyed by frog variant (temperate→ochre) → Nether biomes/
   spawners for natural magma cubes, slimeball breeding.
   No interim recipe, loot-table, or generation substitute.
4. **Consumers**: melt radius pin with the other light-15
   blocks; `instrument = harp` and froglight sound group when
   those fields land (explicit values, never derived).

`--` held until axis placement + tile orientation + survival
source (frog eats tiny magma cube → ochre) work end-to-end;
registration alone earns `-` (studied), never `--`.

## 5. Owner questions

- Pillar retrofit timing: allocate froglight's 3 axis states
  now and retrofit basalt/quartz pillar/purpur pillar/hay/bone
  axis states in the same wave, or froglight-only now and accept
  a second pillar allocation later? (Append-only ids either
  way; one wave is cheaper but touches five landed blocks.)
- Family wave vs ochre-first: all three colours share every
  system; recommend one 9-state wave, ochre as representative.
- UV-rotation interim acceptable for x/z side stripes, or hold
  x/z allocation until the mesher rotation wave? (Recommend
  allocate all 3 axes now — state layout is append-only and
  correct; only stripe direction is interim.)
- Does creative-only registration satisfy the current
  registration-first phase for a block whose source is two mobs
  and a dimension away, or hold the row until the frog wave?
