# Library Guide: `zc-replay`

## 1. Purpose and Non-Goals

`zc-replay` owns the deterministic replay recording format (`ZCREP001` v1), random-access seek reconstruction, cinematic camera spline, and piecewise-linear time remap for ZaCraftntion:
- Hand-written, zero-external-dependency binary codec for `.zcrep` (`ZCREP001` v1) using tagged IEEE 802.3 CRC32 sections matching `zc-save`'s framing rules.
- `Recorder` API (`Recorder::new`, `push_checkpoint`, `push_frame`, `set_camera_track`, `set_time_remap`, `finish`) enforcing tick-0 checkpoint presence, strict tick monotonicity, ascending-`id` entity ordering, caller edit order, and finite float canonicalization.
- `Replay` playback API (`Replay::load`, `duration_ticks`, `checkpoint_ticks`, `seek`) reconstructing exact world, player, entity, and time state at any tick `0..=duration_ticks`.
- Pure `f64` uniform Catmull-Rom cinematic camera spline (`CameraTrack`, `CameraKeyframe`, `CameraPose`) with wrap-aware shortest-arc yaw/roll interpolation and clamped pitch/FOV.
- Piecewise-linear monotonic `TimeRemap` (`replay_tick -> source_tick`) for slow-motion, freeze-frame, and fast-forward playback.

`zc-replay` deliberately does **not** own:
- World storage, heightmap rules, or `world_hash()` (`zc-world`).
- Block catalog definitions (`zc-registry`).
- Checkpoint world persistence format `ZCSAVE01` (`zc-save` — `zc-replay` stores checkpoint bytes opaquely and delegates header inspection and world decoding to `zc-save`).
- Light propagation or relighting after `seek` (`zc-lighting` — loaded checkpoint worlds have uniform `0` light; callers relight and mesh after `seek`).
- Simulation stepping, physics, or entity AI (`zc-sim`, `zc-physics`, `zc-entities`).
- Rendering, UI timeline scrubbing, video/frame export, audio, or filesystem/IndexedDB I/O (`zc-game` / platform adapters).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — `BlockStateId`, `Registry` (registry-key resolution for block edit palettes and checkpoint loading).
  - `zc-world` — `BlockPos`, `World` (applying block edits during `seek`).
  - `zc-save` — `SaveError`, `SaveMetadata`, `PlayerSave`, `HOTBAR_SLOTS`, `inspect_header`, `load_world` (checkpoint header validation on `Recorder::push_checkpoint`, full checkpoint validation against `Registry` on `Replay::load`, and world reconstruction on `seek`).
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Edition & portability: Rust edition `2021` (no `let`-chains), no OS, filesystem, thread, wall-clock, or GPU dependencies; `wasm32`-ready (pure `&[u8]` / `Vec<u8>` API).
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs`.

## 3. Concepts and Invariants

### 3.1 Seek Semantics (Normative)
Given checkpoints at strictly increasing ticks $c_0 = 0 < c_1 < \dots < c_{k-1}$ and delta frames at strictly increasing ticks $f_0 < f_1 < \dots < f_{m-1}$ (gaps between frame ticks are permitted):
- `duration_ticks` is $\max(c_{k-1}, f_{m-1})$ (or $c_{k-1}$ if $m = 0$).
- `seek(t)`:
  1. If $t > \text{duration\_ticks}$, returns `Err(ReplayError::TickOutOfRange { tick: t, duration_ticks })`.
  2. Selects the latest checkpoint $C$ with $C.\text{tick} \le t$ (guaranteed to exist since $c_0 = 0$).
  3. Decodes $C.\text{save\_bytes}$ via `zc_save::load_world(&C.save_bytes, &registry)` yielding `world`, `meta`, and checkpoint `entities`.
  4. For every delta frame $F$ with $C.\text{tick} < F.\text{tick} \le t$ (half-open interval $(C.\text{tick}, t]$ in ascending tick order), applies each block edit in `F.edits` in exact caller order via `world.set_block(edit.pos, resolved_state_id, &registry)`. Edits recorded at $F.\text{tick} == C.\text{tick}$ are **never** applied by `seek` (because the checkpoint snapshot at $C.\text{tick}$ already captures world state at $C.\text{tick}$), though their keys are still validated in the block palette on `load`; recorders should emit empty `edits` on checkpoint ticks.
  5. Selects the latest frame $F_{\text{latest}}$ in the closed interval $[C.\text{tick}, t]$ (i.e. $C.\text{tick} \le F_{\text{latest}}.\text{tick} \le t$):
     - If $F_{\text{latest}}$ exists: `player`, `entities`, and `day_ticks` come from $F_{\text{latest}}$.
     - If no frame exists in $[C.\text{tick}, t]$ (e.g., checkpoint-only replay, gap before first frame, or frame gap across a checkpoint boundary): `player = PlayerFrame::from_player_save(&meta.player)`, `day_ticks = meta.day_ticks`, and `entities` are synthesized from checkpoint `loaded.entities` with sequential 1-based IDs (`1, 2, ...`) and `hurt_flash = 0`.
  6. Returns `ReplayState { world, meta, player, entities, day_ticks, tick: t }`, where `meta` is the selected checkpoint's `SaveMetadata` at `C.tick`.
- **Lighting & `world_hash()` note:** Inherited from `zc-save`: `load_world` produces uniform `0` sky/block light and recomputed heightmaps. Seeking reproduces the exact `world_hash()` of an unlit (or light-cleared) recorded world; lit worlds require identical relighting via `zc-lighting` after `seek`.

### 3.2 Determinism
Identical recorder inputs always produce byte-for-byte identical `.zcrep` files:
- Sections are emitted in canonical tag order: `1 (HEADER)`, `2 (CHECKPOINTS)`, `3 (FRAMES)`, optional `4 (CAMERA_TRACK)` (omitted if absent or empty), optional `5 (TIME_REMAP)` (omitted if absent or empty). The decoder accepts sections in any order, rejects duplicates of known tags `1..=5`, and skips unknown tags (`0` or `>= 6`).
- Entity-kind and block-key palettes in `FRAMES` are ordered strictly by **first occurrence** in ascending frame order.
- Entities within every frame are strictly sorted by ascending `id` (enforced on both `Recorder::push_frame` and `Replay::load`).
- Block edits within every frame preserve exact caller order.
- Negative zero (`-0.0`) floats are canonicalized to `+0.0` on encode and normalized to `+0.0` on decode.

### 3.3 Camera Spline Math (Normative)
Let a `CameraTrack` hold $n$ keyframes sorted strictly by ascending `tick` (duplicate ticks on insertion resolve with **last wins**):
- **Empty track or non-finite `tick_f64`:** `sample(tick_f64)` returns `None`.
- **Single keyframe ($n = 1$) or clamped endpoints (`tick_f64 <= k[0].tick` or `tick_f64 >= k[n-1].tick`):** holds the endpoint keyframe's `pos`, with `yaw`/`roll` wrapped via `wrap_angle_rad`, `pitch` clamped to $[-\pi/2, +\pi/2]$, and `fov_deg` clamped to $[30.0, 110.0]$.
- **Interior segment:** Find $i$ such that $t_1 = k[i].\text{tick} \le t \le k[i+1].\text{tick} = t_2$. Local normalized parameter:
  $$u = \mathrm{clamp}\!\left(\frac{t - t_1}{t_2 - t_1},\; 0,\; 1\right)$$
- **Position (Uniform Catmull-Rom, tension $\tau = 0.5$, clamped phantom endpoints):**
  $$P_0 = k[\max(i, 1) - 1].\text{pos} \text{ (or } k[0].\text{pos} \text{ if } i = 0\text{)},\quad P_1 = k[i].\text{pos},\quad P_2 = k[i+1].\text{pos},\quad P_3 = k[\min(i+2, n-1)].\text{pos}$$
  $$P(u) = \frac{1}{2}\Big[(2P_1) + (-P_0 + P_2)u + (2P_0 - 5P_1 + 4P_2 - P_3)u^2 + (-P_0 + 3P_1 - 3P_2 + P_3)u^3\Big]$$
  At $u = 0.5$: $P(0.5) = \frac{1}{16}(-P_0 + 9P_1 + 9P_2 - P_3)$.
- **Yaw & Roll (Wrap-aware shortest-arc interpolation):**
  $$\mathrm{wrap}(a) \in [-\pi, \pi)$$
  (Values that round up to $+\pi$ under IEEE-754 `rem_euclid` are folded to $-\pi$; non-finite inputs return `0.0`.)
  $$\Delta(\alpha, \beta) = \mathrm{wrap}(\mathrm{wrap}(\beta) - \mathrm{wrap}(\alpha))$$
  $$\theta(u) = \mathrm{wrap}\big(\mathrm{wrap}(\theta_1) + \Delta(\mathrm{wrap}(\theta_1), \theta_2)\,u\big)$$
- **Pitch & FOV (Linear, clamped):**
  $$\mathrm{pitch}(u) = \mathrm{clamp}\big(\mathrm{clamp}(\mathrm{pitch}_1) + (\mathrm{clamp}(\mathrm{pitch}_2) - \mathrm{clamp}(\mathrm{pitch}_1))\,u,\; -\tfrac{\pi}{2},\; +\tfrac{\pi}{2}\big)$$
  $$\mathrm{fov\_deg}(u) = \mathrm{clamp}\big(\mathrm{clamp}(\mathrm{fov}_1) + (\mathrm{clamp}(\mathrm{fov}_2) - \mathrm{clamp}(\mathrm{fov}_1))\,u,\; 30.0,\; 110.0\big)$$

### 3.4 Time Remap Math (Normative)
`TimeRemap` stores $m$ control points $(r_j, s_j)$ with finite $r_j \ge 0$, $s_j \ge 0$, strictly increasing $r_0 < r_1 < \dots < r_{m-1}$, and non-decreasing $s_0 \le s_1 \le \dots \le s_{m-1}$:
- Non-finite `replay_tick` returns `0.0`.
- Empty ($m = 0$, identity): `sample(t) = t.max(0.0)`.
- $m = 1$ or $t \le r_0$: returns $s_0$. $t \ge r_{m-1}$: returns $s_{m-1}$.
- Interior segment $r_i \le t \le r_{i+1}$:
  $$s(t) = s_i + \frac{t - r_i}{r_{i+1} - r_i}\,(s_{i+1} - s_i)$$

### 3.5 Hostile-Input Safety & Forward Compatibility
- Every untrusted count, section frame, string length, and palette length is checked against hard caps and `count * min_entry_bytes <= remaining` (via `checked_mul`) before allocating.
- Unknown section tags (`0` or `>= 6`) are validated for `MAX_SECTIONS`, `MAX_SECTION_BYTES`, remaining bounds, and IEEE CRC32 (`tag || length || payload`), then skipped and counted in `Replay::unknown_section_count()`.
- All decode, seek, spline, and remap functions are panic-free on arbitrary inputs.

## 4. Public API Reference

### Constants

```rust
pub const MAGIC: [u8; 8] = *b"ZCREP001";
pub const FORMAT_VERSION: u32 = 1;
pub const DEFAULT_CHECKPOINT_INTERVAL: u64 = 600;
pub const HOTBAR_SLOTS: usize = zc_save::HOTBAR_SLOTS; // 9

pub const SECTION_TAG_HEADER: u32 = 1;
pub const SECTION_TAG_CHECKPOINTS: u32 = 2;
pub const SECTION_TAG_FRAMES: u32 = 3;
pub const SECTION_TAG_CAMERA_TRACK: u32 = 4;
pub const SECTION_TAG_TIME_REMAP: u32 = 5;

pub const MAX_FILE_BYTES: usize = 512 * 1024 * 1024;      // 512 MiB
pub const MAX_SECTION_BYTES: u64 = 512 * 1024 * 1024;     // 512 MiB
pub const MAX_SECTIONS: usize = 64;
pub const MAX_FRAMES: usize = 2_000_000;
pub const MAX_EDITS_PER_FRAME: usize = 65_536;
pub const MAX_ENTITIES_PER_FRAME: usize = 4_096;
pub const MAX_CHECKPOINTS: usize = 4_096;
pub const MAX_KEY_LEN: usize = 256;
pub const MAX_BLOCK_PALETTE: usize = 65_536;
pub const MAX_ENTITY_KIND_PALETTE: usize = 4_096;
pub const MAX_CAMERA_KEYFRAMES: usize = 65_536;
pub const MAX_TIME_REMAP_POINTS: usize = 65_536;

pub const MIN_FOV_DEG: f64 = 30.0;
pub const MAX_FOV_DEG: f64 = 110.0;
pub const MIN_PITCH_RAD: f64 = -std::f64::consts::FRAC_PI_2;
pub const MAX_PITCH_RAD: f64 = std::f64::consts::FRAC_PI_2;
```

### Data Types

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerFrame {
    pub feet: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub fly: bool,
    pub selected_slot: u8,
    pub health: f32,
}
impl PlayerFrame {
    pub const fn from_player_save(save: &zc_save::PlayerSave) -> Self;
}

#[derive(Clone, Debug, PartialEq)]
pub struct EntityFrame {
    pub id: u64,
    pub kind_key: String,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub health: f32,
    pub hurt_flash: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEditFrame {
    pub pos: zc_world::BlockPos,
    pub new_state_key: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReplayFrame {
    pub tick: u64,
    pub day_ticks: u64,
    pub player: PlayerFrame,
    pub entities: Vec<EntityFrame>,
    pub edits: Vec<BlockEditFrame>,
}

#[derive(Clone, Debug)]
pub struct ReplayState {
    pub world: zc_world::World,
    pub meta: zc_save::SaveMetadata,
    pub player: PlayerFrame,
    pub entities: Vec<EntityFrame>,
    pub day_ticks: u64,
    pub tick: u64,
}
```

### `Recorder`

```rust
#[derive(Clone, Debug)]
pub struct Recorder { /* private */ }

impl Recorder {
    pub const fn new(checkpoint_interval: u64) -> Self;
    pub const fn checkpoint_interval(&self) -> u64;
    pub fn checkpoint_count(&self) -> usize;
    pub fn frame_count(&self) -> usize;
    pub fn set_camera_track(&mut self, track: CameraTrack);
    pub fn set_time_remap(&mut self, remap: TimeRemap);
    pub fn push_checkpoint(&mut self, tick: u64, save_bytes: Vec<u8>) -> Result<(), ReplayError>;
    pub fn push_frame(&mut self, frame: ReplayFrame) -> Result<(), ReplayError>;
    pub fn finish(self) -> Result<Vec<u8>, ReplayError>;
}
```

### `Replay`

```rust
#[derive(Clone, Debug)]
pub struct Replay { /* private */ }

impl Replay {
    pub fn load(bytes: &[u8], registry: &zc_registry::Registry) -> Result<Self, ReplayError>;
    pub const fn checkpoint_interval(&self) -> u64;
    pub const fn duration_ticks(&self) -> u64;
    pub fn checkpoint_ticks(&self) -> Vec<u64>;
    pub fn frame_count(&self) -> usize;
    pub fn camera_track(&self) -> Option<&CameraTrack>;
    pub fn time_remap(&self) -> Option<&TimeRemap>;
    pub const fn unknown_section_count(&self) -> usize;
    pub fn seek(&self, tick: u64) -> Result<ReplayState, ReplayError>;
}
```

### `CameraKeyframe`, `CameraPose`, `CameraTrack`, and Math Helpers

```rust
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CameraKeyframe {
    pub tick: u64,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    pub fov_deg: f64,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CameraPose {
    pub pos: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    pub fov_deg: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraTrack { /* private */ }

impl CameraTrack {
    pub const fn new() -> Self;
    pub fn from_keyframes(keyframes: &[CameraKeyframe]) -> Result<Self, ReplayError>;
    pub fn push(&mut self, keyframe: CameraKeyframe) -> Result<(), ReplayError>;
    pub fn keyframes(&self) -> &[CameraKeyframe];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn sample(&self, tick_f64: f64) -> Option<CameraPose>;
}

pub fn wrap_angle_rad(angle: f64) -> f64;
pub fn shortest_angle_delta(from: f64, to: f64) -> f64;
pub fn clamp_pitch(pitch: f64) -> f64;
pub fn clamp_fov_deg(fov_deg: f64) -> f64;
pub fn catmull_rom_f64(p0: f64, p1: f64, p2: f64, p3: f64, u: f64) -> f64;
pub fn crc32_ieee(data: &[u8]) -> u32;
```

### `TimeRemapPoint` and `TimeRemap`

```rust
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TimeRemapPoint {
    pub replay_tick: f64,
    pub source_tick: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimeRemap { /* private */ }

impl TimeRemap {
    pub const fn identity() -> Self;
    pub fn new(points: Vec<TimeRemapPoint>) -> Result<Self, ReplayError>;
    pub fn push(&mut self, point: TimeRemapPoint) -> Result<(), ReplayError>;
    pub fn points(&self) -> &[TimeRemapPoint];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn sample(&self, replay_tick: f64) -> f64;
}
```

### `ReplayError`

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    FileTooLarge { size: usize, max: usize },
    UnexpectedEof { needed: usize, remaining: usize },
    InvalidMagic { found: [u8; 8] },
    UnsupportedVersion { found: u32, expected: u32 },
    TooManySections { max: usize },
    SectionTooLarge { tag: u32, length: u64, max: u64 },
    SectionLengthOutOfBounds { tag: u32, length: u64, remaining: usize },
    CrcMismatch { tag: u32, expected: u32, actual: u32 },
    DuplicateSection { tag: u32 },
    MissingSection { tag: u32 },
    TrailingData { extra_bytes: usize },
    TrailingSectionData { tag: u32, extra_bytes: usize },
    InvalidBool { field: &'static str, value: u8 },
    InvalidUtf8 { field: &'static str },
    NonFiniteFloat { field: &'static str },
    NegativeValue { field: &'static str },
    InvalidSelectedSlot { slot: u8 },
    StringTooLong { field: &'static str, len: usize, max: usize },
    EmptyKey { field: &'static str },
    InvalidKey { field: &'static str, key: String },
    VarintOverflow,
    NonCanonicalVarint,
    InvalidCheckpointInterval,
    MissingTickZeroCheckpoint,
    EmptyCheckpointPayload { tick: u64 },
    NonMonotonicCheckpointTick { previous: u64, got: u64 },
    NonMonotonicFrameTick { previous: u64, got: u64 },
    EntitiesNotSorted { previous_id: u64, got_id: u64 },
    DurationMismatch { header: u64, computed: u64 },
    TickOutOfRange { tick: u64, duration_ticks: u64 },
    TooManyCheckpoints { count: usize, max: usize },
    TooManyFrames { count: usize, max: usize },
    TooManyEntitiesInFrame { count: usize, max: usize },
    TooManyEditsInFrame { count: usize, max: usize },
    TooManyPaletteEntries { field: &'static str, count: usize, max: usize },
    DuplicatePaletteEntry { field: &'static str, key: String },
    UnusedPaletteEntry { field: &'static str, index: usize },
    PaletteIndexOutOfBounds { field: &'static str, index: u32, palette_len: usize },
    UnknownBlockKey { key: String },
    TooManyCameraKeyframes { count: usize, max: usize },
    NonMonotonicCameraTick { previous: u64, got: u64 },
    TooManyTimeRemapPoints { count: usize, max: usize },
    NonMonotonicTimeRemap { index: usize },
    CheckpointSaveError { tick: u64, source: zc_save::SaveError },
    WorldEditError { tick: u64, pos: zc_world::BlockPos, source: zc_world::WorldError },
}
impl fmt::Display for ReplayError { ... }
impl std::error::Error for ReplayError {}
```

## 5. Data Layout and Memory (Byte-Exact `ZCREP001` v1 Specification)

This section is the normative wire specification.

### 5.1 Primitive Encodings
- **Fixed integers (`u8`, `u32`, `i32`, `u64`):** Little-endian two's complement.
- **Floating point (`f32`, `f64`):** IEEE-754 bit pattern (`to_bits()`) in little-endian. Non-finite (`NaN`, `±inf`) rejected (`NonFiniteFloat`). `-0.0` canonicalized to `+0.0` on encode and normalized to `+0.0` on decode.
- **Boolean (`bool`):** 1 byte: `0x00` = `false`, `0x01` = `true`; `>= 0x02` -> `InvalidBool`.
- **Namespaced key (`key`):** `byte_len: u32 LE` (`1..=256`) + UTF-8 bytes matching `<namespace>:<name>` (`namespace`: `[a-z0-9_.-]+`, `name`: `[a-z0-9_./-]+`).
- **Canonical unsigned LEB128 varints:**
  - `varint_u32`: 1..=5 bytes; 5th byte `<= 0x0F`; no trailing `0x00` byte when `i > 0`.
  - `varint_u64`: 1..=10 bytes; 10th byte `<= 0x01`; no trailing `0x00` byte when `i > 0`.
- **IEEE 802.3 CRC32:** Polynomial `0xEDB88320`, init `0xFFFFFFFF`, final XOR `0xFFFFFFFF`, stored as `u32 LE` (`crc32(b"123456789") == 0xCBF43926`).

### 5.2 Top-Level Framing
Maximum total file length: `MAX_FILE_BYTES = 536_870_912` (512 MiB).

| Offset | Size (B) | Field | Value / Notes |
|--------|----------|-------|---------------|
| `0` | `8` | `magic` | Exact ASCII `"ZCREP001"` (`5A 43 52 45 50 30 30 31`) |
| `8` | `4` | `format_version` | `u32 LE = 1` |
| `12` | variable | `sections[]` | `3..=MAX_SECTIONS (64)` tagged section frames until exact EOF |

Each section frame:

| Field | Size (B) | Type | Notes |
|-------|----------|------|-------|
| `tag` | `4` | `u32 LE` | `1` HEADER, `2` CHECKPOINTS, `3` FRAMES, `4` CAMERA_TRACK (opt), `5` TIME_REMAP (opt), other = unknown |
| `length` | `8` | `u64 LE` | Byte length of `payload` (`<= MAX_SECTION_BYTES`) |
| `payload` | `length` | `[u8; length]` | Section payload |
| `crc32` | `4` | `u32 LE` | IEEE CRC32 over `tag (4 B LE) \|\| length (8 B LE) \|\| payload` |

### 5.3 Section `1`: `HEADER` (Required, 16 B)
1. `checkpoint_interval: u64 LE` (`>= 1`; nominal cadence metadata — actual checkpoint ticks only need to start at `0` and be strictly increasing).
2. `duration_ticks: u64 LE` (must equal `max(last_checkpoint_tick, last_frame_tick_or_0)`).

### 5.4 Section `2`: `CHECKPOINTS` (Required)
1. `count: u32 LE` (`1 <= count <= 4_096`; count × 17 B guard).
2. `count` records (first `tick == 0`, strictly increasing `tick`):
   - `tick: u64 LE`
   - `byte_len: u64 LE` (`1 <= byte_len <= MAX_SECTION_BYTES`)
   - `save_bytes: [u8; byte_len]` — opaque `ZCSAVE01` payload (header validated on `Recorder::push_checkpoint` via `zc_save::inspect_header`; fully decoded and validated against `Registry` on `Replay::load` via `zc_save::load_world`, dropping each world immediately so peak RAM remains O(1 checkpoint)).

### 5.5 Section `3`: `FRAMES` (Required)
1. `entity_kind_palette_len: u32 LE` (`<= 4_096`; count × 7 B guard) + `entity_kind_palette: [key]` (encoder emits canonical first-occurrence order; decoder enforces valid key syntax, uniqueness, bounds, and zero unused entries).
2. `block_key_palette_len: u32 LE` (`<= 65_536`; count × 7 B guard) + `block_key_palette: [key]` (encoder emits canonical first-occurrence order; decoder enforces valid key syntax, uniqueness, bounds, zero unused entries, and `Registry::id_by_key` resolution).
3. `frame_count: u32 LE` (`<= 2_000_000`; count × 50 B guard) + `frame_count` frames (strictly increasing `tick`):
   - `tick: varint_u64`
   - `day_ticks: varint_u64`
   - `player`: `feet (3 × f64)`, `yaw (f64)`, `pitch (f64)`, `fly (bool)`, `selected_slot (u8, 0..=8)`, `health (f32, >= 0.0)` (46 B fixed)
   - `entity_count: varint_u32` (`<= 4_096`; count × 39 B guard) + `entity_count` entities (strictly ascending `id`):
     - `id: varint_u64`, `kind_idx: varint_u32`, `feet (3 × f64)`, `yaw (f64)`, `health (f32, >= 0.0)`, `hurt_flash (u8)`
   - `edit_count: varint_u32` (`<= 65_536`; count × 13 B guard) + `edit_count` edits (caller order preserved):
     - `pos_x (i32 LE)`, `pos_y (i32 LE)`, `pos_z (i32 LE)`, `state_idx: varint_u32`

### 5.6 Section `4`: `CAMERA_TRACK` (Optional)
1. `count: u32 LE` (`<= 65_536`; count × 64 B guard). Encoder omits section `4` when absent or empty; decoder accepts an explicit `count == 0` section as `Some(CameraTrack::new())`.
2. `count` keyframes (strictly increasing `tick`): `tick (u64 LE)`, `pos (3 × f64)`, `yaw (f64)`, `pitch (f64)`, `roll (f64)`, `fov_deg (f64)`.

### 5.7 Section `5`: `TIME_REMAP` (Optional)
1. `count: u32 LE` (`<= 65_536`; count × 16 B guard). Encoder omits section `5` when absent or empty; decoder accepts an explicit `count == 0` section as `Some(TimeRemap::identity())`.
2. `count` points (`replay_tick` strictly increasing `>= 0.0`, `source_tick` non-decreasing `>= 0.0`): `replay_tick (f64)`, `source_tick (f64)`.

## 6. Errors and Edge Cases

- Every malformed wire byte, cap overflow, unknown registry key, non-monotonic tick, unsorted entity list, or out-of-range seek returns a typed `ReplayError`.
- `Replay::load` validates every checkpoint payload completely against `registry` via `zc_save::load_world` (dropping each decoded `LoadedSave` immediately so peak RAM remains O(1 checkpoint)), eliminating seek-time checkpoint bombs and smaller-registry surprises during playback or export.
- `Recorder::push_checkpoint` validates `ZCSAVE01` framing/headers via `zc_save::inspect_header` so malformed checkpoint bytes are rejected at record time.
- `Replay::seek` pre-resolved `BlockStateId`s avoid string/hash lookups during 599-delta replay playback.

## 7. Testing

Total test suite: **22 tests** (`4` unit tests + `17` integration tests in `crates/zc-replay/tests/replay_tests.rs` + `1` crate doc-test in `src/lib.rs`), verified against the real workspace `zc-registry`, `zc-world`, and `zc-save` crates:
- Unit tests: IEEE CRC32 check vectors; `varint_u32` / `varint_u64` boundary roundtrips; non-canonical and overflow varint rejections.
- Integration tests:
  - `scripted_session_1300_ticks_exact_seek_and_boundaries` — 1301-tick session (fluids + redstone + slabs + moving player + 3 entities + checkpoints at 0/600/1200), exact `world_hash()` and player/entity equality every 37th tick + all boundaries.
  - `frame_tick_gaps_caller_edit_order_and_checkpoint_only_fallback` — frame gaps, multi-edit caller order on same cell, checkpoint-only fallback.
  - `seek_frame_gap_across_checkpoint_uses_checkpoint_state_not_stale_frame` — verifies frame gaps across checkpoint boundaries fall back to the checkpoint's player/entities/day_ticks rather than a stale pre-checkpoint frame.
  - `seek_excludes_edits_at_checkpoint_tick_but_uses_frame_player_and_entities` — verifies checkpoint-tick edits are not re-applied while same-tick frame player/entities/day_ticks are preserved.
  - `hostile_checkpoint_seek_time_bomb_rejected_at_load` — verifies malformed inner `ZCSAVE01` chunk payloads (that pass `inspect_header`) fail immediately on `Replay::load`.
  - `load_with_smaller_registry_rejected_at_load_for_checkpoint_blocks` — verifies `Replay::load` with a smaller `Registry` fails immediately on missing checkpoint block keys.
  - `recorder_push_checkpoint_rejects_invalid_save_bytes` — verifies `Recorder::push_checkpoint` rejects non-`ZCSAVE01` payloads at record time.
  - `determinism_and_negative_zero_canonicalization` — byte-for-byte determinism including `-0.0` canonicalization.
  - `optional_sections_camera_remap_and_unknown_section_skip` — camera track + time remap roundtrip + forward-compatible unknown section skip.
  - `recorder_validation_rejections` — missing tick-0 checkpoint, interval 0, non-monotonic checkpoints/frames, unsorted entities, unknown block registry key.
  - `corruption_matrix_and_cap_rejections` — bad magic/version, exhaustive every-byte truncation, tag/payload/CRC flips, trailing data, duplicate/missing sections, all hard caps, and count×min-size bomb guard.
  - `parser_reordered_sections_empty_optionals_and_field_rejections` — reordered sections, explicit empty optional sections, NaN/negative health, invalid hotbar slot, duplicate entity IDs, invalid keys, and unused palette entries.
  - `fuzz_10000_mutations_no_panics` — 10,000-iteration deterministic SplitMix64 mutation fuzzer with zero panics.
  - `camera_spline_endpoints_catmull_rom_wraps_clamps_and_duplicates` — empty/single track, endpoint hold, last-wins duplicates, hand-computed Catmull-Rom midpoint, `±pi` yaw/roll wrap, pitch/FOV clamps.
  - `camera_wrap_angle_half_open_and_extreme_values` — `[-pi, pi)` half-open guarantee on `-pi - 1e-16`, non-finite safety, extreme `±1e308` angle deltas, exact Catmull-Rom endpoints, and non-finite keyframe rejections.
  - `time_remap_identity_slow_mo_and_non_monotonic_rejected` — identity, 0.5x slow-mo, freeze-frame, 2.0x fast-forward, endpoint hold, non-monotonic/negative/NaN rejections.
  - `time_remap_negative_zero_and_fp_monotonicity` — `+0.0` normalization on `identity().sample(-0.0)`, `±inf` handling, and dense FP monotonicity verification.

### Benchmark (`crates/zc-replay/examples/bench_replay.rs`)
Measured in `--release` on sandbox VM (`rustc 1.100.1`), against the real workspace `zc-registry`, `zc-world`, and `zc-save` crates (including full `zc_save::load_world` checkpoint validation on `Replay::load`):
- Workload: **5×5 chunks**, **1,301 ticks** (`0..=1300`), **3 entities**, **1 block edit/tick** (fluids/redstone/slabs/air), **3 checkpoints** (`0, 600, 1200`), 3 camera keyframes, 4 time remap points.
- Encoded size: **`249,076` bytes** (**`191.45` B/tick** total: `11,841` B checkpoints = `9.10` B/tick + `237,235` B deltas/header/camera/remap = `182.35` B/tick).
- `Replay::load` (200 iters): **`226.307 ms`** total | **`1.132 ms/op`**
- `Replay::seek(599)` worst-case 599 deltas (200 iters): **`121.317 ms`** total | **`0.607 ms/op`**

## 8. Known Limits and Extension Points

- **No stream compression in v1:** Deltas use varints + key palettes only (zero external deps). A future optional compressed-frames section tag or v2 bump can add zstd/deflate without breaking v1 unknown-section skipping.
- **No entity-delta compression in v1:** Each frame stores full entity snapshots (exact `f64` positions, zero quantization drift). High-entity-count replays can add delta/quantized encoding in v2.
- **No incremental seek cache in v1:** Every `seek(tick)` reloads the nearest checkpoint `<= tick` and replays `(checkpoint_tick, tick]`. A playback cursor caching the last reconstructed `(tick, World)` for sequential forward scrubbing belongs in `zc-game`'s Replay Studio controller.
- **No `zc-lighting` relight or video export:** Handled by `zc-lighting`, `zc-meshing`, `zc-render`, and `zc-game`.

## 9. Versioning

- **On-disk format:** `ZCREP001`, `FORMAT_VERSION = 1`.
- **Non-breaking forward extensions:** Adding new optional tagged sections (`tag >= 6`) — v1 readers validate length and CRC32 and skip them cleanly.
- **Breaking format changes (require `FORMAT_VERSION` bump):** Changing magic, header layout, CRC32 polynomial/coverage, varint encoding, section tags `1..=5`, or any existing section payload field order/types.
- **Breaking Rust API changes:** Removing or renaming public structs/fields/constants/functions, or changing `ReplayError` variant payloads.
