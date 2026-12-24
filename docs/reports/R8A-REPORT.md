# R8a Stage Report: `zc-entities` Core

## 1. Summary

Implemented new crate `crates/zc-entities` strictly from the dependency guides (`zc-registry`, `zc-world`, `zc-physics`, `zc-sim`, `zc-behavior`, `ARCHITECTURE.md`) using labelled, discardable test doubles for isolated verification (not included in the deliverable archive).

- Dependencies: `zc-registry`, `zc-world`, `zc-physics` only; zero external dependencies (`std` only).
- Rust edition `2021` syntax only (zero `let`-chains), `#![forbid(unsafe_code)]`, English, zero `HashMap`/`HashSet`.

## 2. AI Rules as Implemented

- **PRNG & Determinism:** `EntityStore` owns a 64-bit `SplitMix64` PRNG (`EntityRng`). Entities live in a contiguous `Vec<Entity>` strictly sorted by ascending session-unique `EntityId(u64)` (never reused). Ticking and snapshotting iterate in ascending `EntityId` order with zero wall-clock or hash-order dependencies.
- **Unloaded Chunks & Void:** Entities in an unloaded chunk (`!world.contains_chunk(chunk_pos)`) are completely frozen (no movement, gravity, AI, damage, `age_ticks`, or RNG). Entities below `MIN_Y` (`-64`) in a loaded chunk take `4.0` HP/tick (`DamageSource::Void`) until dead.
- **Pig & Villager (placeholder):**
  - `Idle`: `20..=80` ticks (1–4 s), with periodic look-around yaw turns every `15..=35` ticks (`±PI/3` rad).
  - `Wander`: `40..=100` ticks (2–5 s) along a random heading at `walk_speed` (`Pig`: `2.2` b/s, `Villager`: `2.0` b/s).
  - `Flee`: triggered on non-fatal damage for `40` ticks (2.0 s) at `1.6x` walk speed away from the damage origin (or random heading if originless).
- **Drop Avoidance:** Grounded `Wander` and `Flee` probe ahead at `half_width + 0.15` and `half_width + 0.6` blocks (`DROP_PROBE_AHEAD`). If the cell at feet Y has no collision and none of `y - 1`, `y - 2`, `y - 3` (`DROP_AVOID_DEPTH = 3`) has collision, horizontal velocity is halted and the mob switches to `Idle` (or reverses heading in `Flee`). `Zombie` ignores drop avoidance while chasing.
- **Zombie:**
  - Enters `Chase` when `player_pos` is within horizontal distance `<= 16.0` blocks (`ZOMBIE_CHASE_RANGE`) and `|player.y - feet.y| <= 4.0` blocks (`ZOMBIE_HEIGHT_BAND`).
  - Steers directly toward player at `2.8` b/s (`ZOMBIE_CHASE_SPEED`).
  - Jumps with `zc_physics::constants::JUMP_VELOCITY` (`8.4` b/s) when grounded in air and horizontally blocked without stepping up (`STEP_HEIGHT = 0.6` handles 0.5-block slabs automatically).
  - Attacks when 3D distance `<= 1.6` blocks (`ZOMBIE_ATTACK_RANGE`) and `attack_cooldown_ticks == 0`, emitting `EntityEvent::AttackPlayer { attacker, kind: Zombie, damage: 3.0 }` with an exact `20`-tick cooldown (`ZOMBIE_ATTACK_COOLDOWN_TICKS`).
  - Reverts to `Idle`/`Wander` when the player leaves range or height band.
- **Swim Buoyancy:** In `Water` or `Lava`, uses `zc_physics::fluid_constants` to apply upward `swim_thrust` against scaled gravity with fluid drag, clamped to `[-max_speed, max_speed]`, plus shoreline ledge-exit assist (`JUMP_VELOCITY * 0.75`) when horizontally blocked with head in air. No drowning in v1.
- **Fall & Lava Damage:**
  - Fall damage: `floor(fall_blocks - 3.0)` HP when `fall_blocks > 3.0` and downward landing speed `>= 12.0` b/s; water/lava resets `fall_distance = 0.0`.
  - Lava damage: `1.0` HP/tick while overlapping lava (`DamageSource::Lava`).
  - Origin-bearing damage applies knockback (`6.0` b/s horizontal away from origin, `4.2` b/s vertical pop) and sets `hurt_flash_ticks = 10`.
- **Natural Surface Spawning:** `spawn_natural_around` / `spawn_natural_kind_around` run up to `count * 8` deterministic PRNG probes inside `radius`, rejecting unloaded chunks, empty columns (`-65`), fluid or non-colliding surfaces, obstructed AABBs, and fluid-overlapping AABBs; places feet on `block_collision_aabb(...).max.y` (full cubes and slabs), stops at store cap, and returns `NaturalSpawnReport { spawned, attempts, failures, cap_reached }`.

## 3. Constants Table

| Constant | Value | Meaning |
|---|---|---|
| `TICK_DT` | `0.05` s | Fixed 20 TPS timestep (`zc_physics::constants::DEFAULT_TICK_DT`) |
| `TICKS_PER_SECOND` | `20` | Fixed tick rate |
| `MAX_ENTITIES` | `1024` | Default entity store cap |
| `MAX_EVENTS_PER_TICK` | `2048` | Bounded per-tick event cap |
| `WANDER_WALK_MIN_TICKS` / `MAX` | `40` / `100` | 2.0–5.0 s wander duration |
| `WANDER_IDLE_MIN_TICKS` / `MAX` | `20` / `80` | 1.0–4.0 s idle duration |
| `LOOK_AROUND_MIN_TICKS` / `MAX` | `15` / `35` | 0.75–1.75 s idle look-around interval |
| `FLEE_SPEED_MULTIPLIER` | `1.6` | Passive flee speed multiplier |
| `FLEE_DURATION_TICKS` | `40` | 2.0 s flee burst duration |
| `ZOMBIE_CHASE_RANGE` | `16.0` blocks | Horizontal detection/chase radius |
| `ZOMBIE_HEIGHT_BAND` | `4.0` blocks | Vertical detection band (`|dy| <= 4.0`) |
| `ZOMBIE_CHASE_SPEED` | `2.8` b/s | Zombie pursuit speed |
| `ZOMBIE_ATTACK_RANGE` | `1.6` blocks | 3D melee attack reach |
| `ZOMBIE_ATTACK_DAMAGE` | `3.0` HP | Zombie melee damage |
| `ZOMBIE_ATTACK_COOLDOWN_TICKS` | `20` ticks | Exact 1.0 s cooldown between attacks |
| `DROP_AVOID_DEPTH` | `3` blocks | Max safe drop depth when wandering/fleeing |
| `DROP_PROBE_AHEAD` | `0.6` blocks | Extra probe distance beyond half-width |
| `FALL_SAFE_BLOCKS` | `3.0` blocks | Safe fall distance before damage |
| `FALL_SPEED_THRESHOLD` | `12.0` b/s | Min downward landing speed for fall damage |
| `LAVA_DAMAGE_PER_TICK` | `1.0` HP | Per-tick lava contact damage |
| `VOID_DAMAGE_PER_TICK` | `4.0` HP | Per-tick void damage below `MIN_Y = -64` |
| `KNOCKBACK_HORIZONTAL` | `6.0` b/s | Horizontal knockback impulse |
| `KNOCKBACK_VERTICAL` | `4.2` b/s | Vertical knockback pop |
| `HURT_FLASH_TICKS` | `10` ticks | 0.5 s hurt-flash counter |
| `NATURAL_SPAWN_ATTEMPTS_PER_ENTITY` | `8` | Max surface probes per requested entity |

Per-kind dimensions & stats:
- `Pig`: `0.9 × 0.9` blocks, `10.0` HP, `2.2` b/s walk.
- `Zombie`: `0.6 × 1.95` blocks, `20.0` HP, `2.0` b/s walk / `2.8` b/s chase.
- `Villager`: `0.6 × 1.95` blocks, `20.0` HP, `2.0` b/s walk.
- `ItemDrop`: `0.25 × 0.25` blocks, `5.0` HP (reserved; refused by v1 `spawn`).

## 4. Exact Verification Results (Sandbox Only)

Environment: sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`, `cargo 1.100.1`, `clippy 0.1.100`, `rustfmt 1.11.0-stable`). Verified against labelled discardable `zc-registry`/`zc-world`/`zc-physics` test doubles.

- **Formatting:** `cargo fmt -p zc-entities -- --check` — **PASS** (exit 0, 0 diffs).
- **Clippy pedantic:** `cargo clippy -p zc-entities --no-deps --all-targets -- -D warnings -W clippy::pedantic` — **PASS** (exit 0, 0 warnings, 0 errors).
- **Tests:** `cargo test -p zc-entities` — **PASS** (`17` integration tests in `tests/entities_tests.rs` + `1` doc-test in `src/lib.rs` = **18 passed, 0 failed, 0 ignored**).
- **Benchmark (`--release`):** `cargo run --release -p zc-entities --example bench_entities`
  - Workload: 100 mixed mobs (`40` Pig, `35` Zombie, `25` Villager), `2,000` ticks after 50 warmup ticks in a 5×5-chunk arena.
  - `total_time_ms`: **`226.663 ms`**
  - `us_per_tick`: **`113.33 µs/tick`**
  - `ns_per_entity_tick`: **`1,133.32 ns/entity-tick`**
  - `living_at_end`: `100` | `total_events`: `3,219` | `final_hash`: `0xdf8f6c0382f534f0`
- **Rust 2021 check:** Static scan confirmed zero `let`-chains in `crates/zc-entities/**/*.rs`.

## 5. Deferred Items

- Entity rendering, animation rigs, and pose interpolation (`zc-render` / `zc-animation`).
- Entity-vs-entity collision/separation and combat hitboxes/projectiles (`zc-entities` R8b).
- Item drops (`EntityKind::ItemDrop` spawn/pickup), loot tables, XP orbs, and inventory.
- Grid/A* pathfinding and line-of-sight raycasting.
- Villager professions, schedules, and trading (`zc-structures` / `zc-entities` expansion).
- Zombie daylight burning, drowning/oxygen, fire ticks, status effects, breeding, and despawning.
- On-disk persistence (`zc-save`) and replay delta encoding (`zc-replay`).

## 6. Packaging

`target/` deleted prior to packaging; nothing published or pushed. Deliverable archive `zacraftntion-r8a-entities.zip` contains:
- `crates/zc-entities/`
- `docs/guides/zc-entities.md`
- `docs/design/R8A-DESIGN-NOTE.md`
- `R8A-REPORT.md`

Exact zip byte size and SHA-256 checksum are computed immediately after archive creation and reported in chat.
