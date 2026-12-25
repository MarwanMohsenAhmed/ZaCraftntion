# ZaCraftntion Architecture

Status: locked direction. R0-R4 (`zc-registry`, `zc-world`, `zc-lighting`,
`zc-terrain`, `zc-meshing`, `zc-render`) implemented, roast-audited library by
library, and verified (123 workspace tests at the render roast). Next stage is
owner-ordered; the map order below remains the default. Changes to this map
require a written rationale in the stage report that proposes them.

## Product

A Minecraft-style voxel game plus a Replay Studio, written cleanly in Rust.
Native builds are the performance ceiling; a WebAssembly build targets the
browser. The renderer is `wgpu` with WGSL shaders, so one renderer codebase
runs on Direct3D 12 (Windows), Vulkan (Windows/Linux/Android), Metal
(Apple), and WebGPU/WebGL2 (browser). Raw DirectX is not used unless a
proven platform-specific requirement appears later.

The TypeScript predecessor proved features and exposed the fidelity gaps
(lighting and world foundations first). It is a behaviour reference only.

## Method: library by library

The engine is decomposed into small crates with one-way dependencies. Each
crate is designed, implemented, tested, benchmarked where relevant, and
documented with a complete guide (`docs/guides/<crate>.md`) before the next
crate starts. A large crate is split into stages with separate acceptance
gates. Future stages are briefed with the guides of their dependencies, not
with the whole source tree.

## Crate map and build order

| # | Crate | Responsibility | Depends on |
|---|-------|----------------|------------|
| 1 | `zc-registry` | Block/item definitions, state IDs, physical/render properties | — |
| 1 | `zc-world` | Chunk/section storage, coordinates, heightmaps, dirty tracking, snapshots, world hash | `zc-registry` |
| 2 | `zc-lighting` | Incremental sky/block light (0–15) propagation and removal across chunk borders | `zc-world`, `zc-registry` |
| 3 | `zc-terrain` | Seeded noise, biomes, heightmap, trees, ores, caves | `zc-world`, `zc-registry` |
| 4 | `zc-meshing` | Section snapshot → vertices/indices, face culling, AO, light attributes, layers | `zc-world`, `zc-registry` |
| 5 | `zc-render` | `wgpu` device, pipelines, chunk GPU buffers, sky, post-processing | `zc-meshing` output types |
| 6 | `zc-physics` | AABB collision, entity/player movement constants | `zc-world`, `zc-registry` |
| 6 | `zc-sim` | Fixed 20 TPS tick, scheduled/random update queues, tick order | `zc-world` |
| 7 | `zc-behavior` | Fluids, redstone, falling blocks, TNT, pistons | `zc-registry`, `zc-world` (schedule requests into the sim queue; no sim dependency, locked R6a) |
| 8 | `zc-entities` | Mobs, AI/pathfinding, combat, projectiles, drops, XP | `zc-physics`, `zc-sim` |
| 9 | `zc-replay` | `.zcrep` format, recorder, checkpoints/deltas, seek reconstruction, camera spline, time remap — DONE R9b + roast | `zc-save`, `zc-world`, `zc-registry` |
| 9 | `zc-save` | `ZCSAVE01` world persistence (key palettes, RLE, CRC sections) — DONE R9a + strict roast; storage adapters deferred | `zc-world`, `zc-registry` |
| 10 | `zc-ui` | Pure UI logic: pause/inventory/settings/death/help, 5x7 font, draw list — DONE R10 | `zc-registry` |
| 10 | `zc-game` | Window, input, audio, editor, Replay Studio; composition root (interim: `zc-render` viewer example wires everything) | all |

Rules:

- Dependencies point one way, downward in this table. No cycles.
- `zc-render` consumes meshing output; it never reads or owns world truth.
- Core crates (`zc-registry` … `zc-sim`) have no GPU/window/OS dependency
  and must compile for `wasm32` as well as native.
- `glam` is the math library when vectors/matrices are needed. Coordinates,
  directions, and AABBs are our own types because they encode game rules.
- No ECS framework until `zc-entities` is designed on its own evidence.

## Additions backlog (owner rule, 2026-12-24)

Follow the base plan above. Anything extra is built as its own engine/crate or
as a modification of the single owning crate in that crate's stage, with its
own brief, guide update, tests, and roast. Extras never smuggle scope into an
unrelated stage.

| Addition | Origin | Owning home when scheduled |
|----------|--------|----------------------------|
| Character/entity animation, rigs, pose state | Original animation engine + FINAL-PLAN-V2 (pose/animation flags, rigs); not yet a Rust crate | `zc-entities` stage, split into `zc-animation` only if it outgrows it |
| Cinematic camera director (spline keyframes, FOV/roll, scrub, export) | FINAL-PLAN-V2 Replay Studio | `zc-replay` + `zc-game` |
| CLI/script control of character and camera | Old CLI-first animation spec; deterministic per-tick input intents proposed 2026-12-24, not yet locked | `zc-sim` input contract + a `zc-cli`/script composition layer |
| Seed control (numeric/hex/text, random, history, typed entry) | Base plan had seeded generation; full UX added in the `zc-render` roast | Done in `zc-render` viewer; launcher/game reuse `parse_seed` |
| Villages and villagers (structures, professions, trading) | Explicitly out of scope in FINAL-PLAN-V2; owner asked 2026-12-24 | Future `zc-structures` for village generation, villager AI/trading in `zc-entities` expansion |
| GPUI launcher | Owner proposal 2026-12-24; GPUI is Apache-2.0, pre-1.0 | Separate `zc-launcher` binary after save/settings contracts exist; never a dependency of the game core |
| Open-source resource pack + loader | Owner order 2026-12-24, R4b before physics; no Mojang assets | `zc-render` loader + bundled licence-safe pack; user packs loaded locally |
| Commands (`/tp`, `/setblock`, `/fill`, `/time`, selectors) | Owner asked 2026-12-24; not in base crate map | Future `zc-commands` engine: parser, dispatcher, permissions, target selectors; chat, CLI, scripts, and command blocks are clients |
| Command block | Owner asked 2026-12-24 | Block + block entity in `zc-behavior`/`zc-game` after redstone and block entities; impulse/chain/repeat and conditional modes staged |
| Chunk streaming (load/unload around player) | Deferred; viewer loads a fixed region. External review 2026-12-25 flagged the seam traps | `zc-world` + `zc-game`: insert/remove must dirty border sections of all 8 loaded neighbors or meshing keeps stale snapshot borders; lighting reads must gate on `contains_chunk` because unloaded sky light reads 15 by design (sunlit snapshot padding), or add `try_get_sky_light -> Option<u8>` then |

## Roast cadence (owner-approved, 2026-12-24)

Roast at lock-in points, not after every small step and not only at the end:
before another engine depends on an API or file format, after the owner can
see/feel the result on his machine, and before hard-to-reverse decisions.
Each roast is a fresh Neon chat on the real source; Muse verifies against the
full workspace, integrates, commits, and pushes before the next stage. Every
build brief also keeps the argue-the-design-first step, because preventing a
flaw is cheaper than roasting it.

| Stop point | Roast scope |
|------------|-------------|
| R4b resource pack, before R5 | Mini-roast: licence provenance per texture, fallback, alpha/mipmaps, pack-format extensibility |
| R5 physics + sim playable slice, after owner test, before behavior | Paired roast: movement/collision feel, tick/input contract, interaction, API other engines will depend on |
| Behavior fluids + falling blocks | Roast before redstone work builds on the update model |
| Behavior redstone + TNT + pistons | Roast; command block reviewed here as a client of behavior and commands |
| `zc-commands` engine | Roast parser, permissions, and selectors before the command block is built on it |
| First village + animated villager slice | Roast structures determinism/performance, rigs/animation, pathfinding before combat/trading expansion |
| `zc-save` format | Strict roast alone before replay: versioning, corruption, compatibility |
| `zc-replay` seek/export slice | Roast reconstruction correctness, size, seek performance |
| Full game loop (menu, create world, play, save, reopen) | Integration roast of `zc-game`; GPUI launcher roasted separately for version pinning, update path, and security |

## World invariants (locked)

- Y-up, right-handed, 1 unit = 1 block.
- World height `y = -64..=191` (256 blocks, 16 sections of 16³).
- `BlockStateId` is a `u16`; `0` is always air.
- A non-empty section stores blocks as a flat `Box<[u16; 4096]>`; an empty
  section collapses and stores nothing. Palette compression is a save/replay
  concern, not the in-RAM layout.
- Sky and block light are stored as nibble arrays (`[u8; 2048]` per section)
  in the world data; `zc-lighting` owns the algorithms, not the storage.
- The world has one owner. Systems borrow it; parallel jobs (terrain,
  meshing) receive owned snapshots and return owned results. No
  `Rc<RefCell<…>>` in core crates.
- Determinism: hash-map iteration order must never affect simulation,
  generation, hashing, or replay. Anything order-sensitive sorts explicitly.
- Editing a block marks its section dirty, plus neighbour sections when the
  block sits on a section/chunk border, so remeshing and relighting never
  miss an edge.
- Weak hardware first: Ryzen 5 3400G, integrated Vega (shared RAM), 16 GB.
  Compact data, few draw calls, no per-frame allocation in hot paths.

## Acceptance discipline

Every stage reports: exact commands run, test counts, benchmark numbers with
machine context, what was not verified, and known limits. A stage is done
only when its gate passes; claims without a run are labelled as claims.
Each finished crate adds its guide to `docs/guides/` in the same change.

Dependency notes from the R0 architecture review (`docs/ARCHITECTURE-REVIEW-R0.md`):
`zc-save`/`zc-replay` must serialize a `BlockStateId` ↔ key palette via
`zc-registry`, because raw session `u16` IDs break saves/replays when block
registration order changes. `zc-entities` reads world/registry directly for
pathfinding, line-of-sight, and spawning. World mutators take `&Registry`
as a parameter instead of owning it, avoiding lifetime infection and
`Arc` overhead while validating block IDs and maintaining heightmaps.

## Minecraft world import compatibility

Registering our own blocks (`zc:*` keys, session `u16` state IDs) does not
block importing Minecraft worlds, as long as import/export is a translation
layer in `zc-save`, never a shared identity:

- Minecraft (Java, 1.13+) stores chunks as Anvil region files with NBT
  section palettes of block states: a namespaced `Name`
  (`minecraft:stone`) plus a `Properties` map (`facing`, `half`,
  `waterlogged`, ...), a `DataVersion`, block entities, entities,
  heightmaps, and light arrays. It does not store the numeric IDs our
  registry assigns, and we never store raw session IDs on disk either
  (see the palette rule above).
- Import maps each palette entry through a data-driven table:
  `minecraft:<name>` + properties → our `zc:*` state. Export applies the
  reverse table. The mapping lives in the import adapter (`zc-save`), so
  core crates stay free of Minecraft-version specifics.
- Unknown or modded blocks are never silently turned into air. They import
  as a placeholder state with the original name and properties preserved
  in a per-chunk sidecar, render as an obvious placeholder, and export
  back byte-faithful at the palette level.
- Known hard parts, owned by the import stage, not R0: combinatorial
  property states (stairs/slabs/fences/redstone), block entities (chest
  contents, sign text), entities/items, biome palettes, pre-1.13 numeric
  ID + metadata worlds (DataVersion upgrades), and whether imported light
  arrays are trusted or recomputed by `zc-lighting`.
- Acceptance for that stage: import a real Minecraft world fixture,
  verify block/property counts per palette entry, export it, and reopen
  the export in Minecraft (or an independent parser) with no lost or
  renamed states. Until then, no Minecraft-world compatibility is claimed:
  R0's 25-state registry would map most real-world blocks to the
  placeholder path.
