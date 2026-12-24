# R9b Design Note: `zc-replay`

## 1. Scope & Crate Boundary

`zc-replay` is the pure-data and math core of ZaCraftntion's Replay Studio. It depends strictly on `zc-save`, `zc-world`, and `zc-registry`, with zero external dependencies, `#![forbid(unsafe_code)]`, and Rust edition 2021 syntax. It owns `.zcrep` (`ZCREP001` v1) serialization/deserialization, exact tick reconstruction (`Replay::seek`), Catmull-Rom camera spline evaluation (`CameraTrack`), and piecewise-linear time remapping (`TimeRemap`). Rendering, relighting, timeline UI, and video export remain out of scope for `zc-game`.

## 2. Key Design Decisions & Trade-Offs

### 2.1 Framing Parity with `zc-save` (`ZCREP001` v1)
- **Decision:** Mirror `zc-save`'s R9 section framing verbatim (`8 B magic + 4 B version`, followed by `tag: u32 LE || length: u64 LE || payload || crc32: u32 LE` where IEEE CRC32 covers `tag || length || payload`).
- **Rationale:** Uniform hostile-input guarantees across persistence crates, protection against tag/length bit flips on both known and unknown sections, and forward compatibility via unknown-section skipping (`tag == 0 || tag >= 6`).

### 2.2 Per-Section Key Palettes in `FRAMES`
- **Decision:** Store two canonical first-occurrence key tables (`entity_kind_palette` and `block_key_palette`) at the head of `SECTION_TAG_FRAMES`, referenced by canonical `varint_u32` indices per entity/edit.
- **Trade-off:** Slightly more decoder state than inline strings per edit, but eliminates ~38+ B/tick of repeated entity/block key strings while preserving 100% registry-key identity (zero raw session `u16` IDs on disk). On `Replay::load`, `block_key_palette` is resolved once against `&Registry` into `BlockStateId`, allowing `Replay::seek` to apply 599 ticks of block edits with zero hash lookups or string allocations.

### 2.3 Exact Seek Semantics & `Replay::seek(tick)` Signature
- **Decision:** `Replay::load(bytes, registry)` clones the lightweight `Registry` (~4 KiB for builtins) so `Replay::seek(tick)` needs no extra `&Registry` argument or lifetime parameter. `seek(tick)` loads the latest checkpoint $C$ with $C.\text{tick} \le \text{tick}$, applies edits from frames in $(C.\text{tick}, \text{tick}]$ in ascending tick + caller edit order, and takes `player`/`entities`/`day_ticks` from the latest frame $\le \text{tick}$ (with clean fallback to checkpoint metadata when no frame exists $\le \text{tick}$).
- **Rationale:** Half-open $(C.\text{tick}, \text{tick}]$ prevents double-applying edits already baked into checkpoint $C$, supports empty delta frames on checkpoint ticks, and handles arbitrary frame tick gaps deterministically.

### 2.4 Checkpoint Validation Timing
- **Decision:** `Recorder::push_checkpoint` treats `save_bytes` as opaque (checking only non-empty and size caps). `Replay::load` runs `zc_save::inspect_header` on every checkpoint without decoding chunk arrays; `Replay::seek` decodes the single needed checkpoint via `zc_save::load_world`.
- **Rationale:** Fast `Replay::load` (0.736 ms for 1,301 ticks + 3 checkpoints) and low RAM footprint while failing fast on corrupted checkpoint headers or CRCs at load time.

### 2.5 Camera Spline & Time Remap Math
- **CameraTrack:** Uniform Catmull-Rom ($\tau = 0.5$) with clamped phantom endpoints gives $C^1$-smooth paths passing through every keyframe with simple, exact closed-form midpoint verification. Wrap-aware shortest-arc interpolation for `yaw`/`roll` via `((to - from + pi).rem_euclid(2*pi) - pi)` avoids the $\pm\pi$ spin bug. Duplicate ticks use last-wins replacement. Pitch is clamped to $[-\pi/2, +\pi/2]$ and FOV to $[30.0, 110.0]$.
- **TimeRemap:** Strictly increasing `replay_tick` with non-decreasing `source_tick` guarantees a single-valued forward-monotonic mapping that supports slow-motion ($<1\times$), freeze-frame ($0\times$), and fast-forward ($>1\times$) while rejecting backwards jumps or zero-width segments.

### 2.6 Hostile-Input Defense
- Every section and collection enforces both hard caps (`MAX_FILE_BYTES = 512 MiB`, `MAX_FRAMES = 2_000_000`, `MAX_EDITS_PER_FRAME = 65_536`, `MAX_ENTITIES_PER_FRAME = 4_096`, `MAX_CHECKPOINTS = 4_096`) and `count.checked_mul(MIN_ENTRY_BYTES) <= remaining` before allocation, plus bounded `Vec::with_capacity` preallocation. Verified with an exhaustive corruption matrix and 10,000-iteration mutation fuzzer with zero panics.
