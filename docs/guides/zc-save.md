# Library Guide: `zc-save`

## 1. Purpose and Non-Goals

`zc-save` owns the strict, versioned binary world persistence format (`ZCSAVE01` v1) for ZaCraftntion:
- Deterministic serialization (`save_world`) and hostile-input-safe deserialization (`load_world`) of `zc-world::World`, plain-data world/player metadata (`SaveMetadata`, `PlayerSave`), command blocks (`CommandBlockSave`), and plain-data entities (`EntitySave`).
- Lightweight header and count inspection (`inspect_header` -> `SaveInfo`) without constructing a `World` or decoding chunk/command/entity payloads.
- Hand-written, table-driven IEEE 802.3 CRC32 (`crc32_ieee`) and canonical unsigned LEB128 varint codecs.
- Registry-key-based block identity (per-section palettes and player hotbar stored as UTF-8 registry key strings, never raw session `u16` IDs).

`zc-save` deliberately does **not** own:
- World storage, heightmap rules, or `world_hash()` (`zc-world`).
- Block catalog definitions (`zc-registry`).
- Light propagation or relighting on load (`zc-lighting` — light arrays are intentionally omitted from v1 saves).
- Simulation ticks, entity respawning, or command execution (`zc-sim`, `zc-entities`, `zc-commands`).
- Replay recording or `.zcrep` delta streams (`zc-replay`).
- Filesystem I/O, atomic file replacement, IndexedDB/OPFS browser storage adapters, stream compression (zstd/deflate), or Minecraft Anvil/NBT import-export (deferred to later stages).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — `BlockStateId`, `Registry` (key <-> ID lookup for section palettes and player hotbar).
  - `zc-world` — `World`, `ChunkColumn`, `ChunkSection`, `ChunkPos`, `SECTION_COUNT`, `SECTION_SIZE`, `SECTION_VOLUME`.
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Edition & portability: Rust edition `2021` (no `let`-chains), no OS, filesystem, thread, wall-clock, or GPU dependencies; `wasm32`-ready (pure `&[u8]` / `Vec<u8>` API).
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs`.

## 3. Concepts and Invariants

- **Byte-for-byte determinism:** Identical inputs (and even chunks inserted in different `HashMap` orders or command blocks passed in different slice orders) always produce identical bytes:
  - Sections are emitted in canonical order: `METADATA (1)`, `CHUNKS (2)`, `COMMAND_BLOCKS (3)`, `ENTITIES (4)`.
  - Chunks are emitted in `world.sorted_chunk_positions()` ascending `(x, z)` order.
  - Per-section palettes are ordered by **first occurrence in canonical YZX scan order** (`idx = (y << 8) | (z << 4) | x` for `y = 0..16`, `z = 0..16`, `x = 0..16`, matching `zc_world::section_index(x, y, z)`).
  - RLE runs are maximal contiguous runs in YZX scan order.
  - Command blocks are sorted lexicographically by `pos: [i32; 3]` (`x`, then `y`, then `z`).
  - Entities are emitted in caller slice order (callers should pass deterministic ascending `EntityId` order from `zc_entities::EntityStore::snapshots()`).
- **No raw session IDs on disk:** Both section palettes and `player.hotbar` are serialized strictly as length-prefixed UTF-8 registry key strings (`BlockDef::key`), never raw `u16` `BlockStateId` values. Saves remain valid even if block registration order changes across builds.
- **Fail loudly on unknown block keys:** v1 never substitutes air or a placeholder for an unrecognized key. Any unknown key in `player.hotbar` or a section palette returns `Err(SaveError::UnknownBlockKey { key })` identifying the first unknown key encountered.
- **Light is not saved (relight on load):** Sky and block light nibble arrays are purely derived from block geometry and neighbor chunks. Omitting them saves up to 4 KiB per section (uncompressed) and prevents stale or tampered light from persisting across lighting-rule fixes. Loaded chunks have uniform `0` sky/block light and freshly recomputed heightmaps (`ChunkColumn::recompute_heightmaps`); callers must run `zc-lighting` and mark chunks dirty for meshing after `load_world`.
- **Hostile-input safety:** Every untrusted length, section frame, string length, and entry count is validated against hard caps and remaining bytes *before* any heap allocation. All decoding and inspection paths are panic-free on arbitrary byte slices.
- **Forward compatibility:** Unknown section tags are skipped by both `load_world` and `inspect_header` after verifying section length caps, remaining-byte bounds, total section count cap (`MAX_SECTIONS`), and the section's IEEE CRC32 checksum. Trailing garbage after sections or unconsumed bytes inside any known section are errors.

## 4. Public API Reference

### Constants

```rust
pub const MAGIC: [u8; 8] = *b"ZCSAVE01";
pub const FORMAT_VERSION: u32 = 1;
pub const HOTBAR_SLOTS: usize = 9;

pub const SECTION_TAG_METADATA: u32 = 1;
pub const SECTION_TAG_CHUNKS: u32 = 2;
pub const SECTION_TAG_COMMAND_BLOCKS: u32 = 3;
pub const SECTION_TAG_ENTITIES: u32 = 4;

pub const MAX_FILE_BYTES: usize = 256 * 1024 * 1024;      // 256 MiB
pub const MAX_SECTION_BYTES: u64 = 256 * 1024 * 1024;     // 256 MiB
pub const MAX_SECTIONS: usize = 64;
pub const MAX_CHUNKS: usize = 65_536;
pub const MAX_PALETTE_SIZE: usize = 4096;                 // zc_world::SECTION_VOLUME
pub const MAX_RLE_RUNS: usize = 4096;                     // zc_world::SECTION_VOLUME
pub const MAX_KEY_LEN: usize = 256;
pub const MAX_COMMAND_BLOCKS: usize = 65_536;
pub const MAX_COMMAND_LEN: usize = 4096;
pub const MAX_ENTITIES: usize = 65_536;
```

### Data Types

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerSave {
    pub feet: [f64; 3],
    pub velocity: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub fly: bool,
    pub selected_slot: u8,
    pub hotbar: [BlockStateId; HOTBAR_SLOTS],
    pub health: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SaveMetadata {
    pub seed: u64,
    pub day_ticks: u64,
    pub game_tick: u64,
    pub player: PlayerSave,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBlockSave {
    pub pos: [i32; 3],
    pub command: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EntitySave {
    pub kind_key: String,
    pub feet: [f64; 3],
    pub yaw: f64,
    pub health: f32,
}

#[derive(Clone, Debug)]
pub struct LoadedSave {
    pub world: World,
    pub meta: SaveMetadata,
    pub commands: Vec<CommandBlockSave>,
    pub entities: Vec<EntitySave>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveInfo {
    pub format_version: u32,
    pub seed: u64,
    pub day_ticks: u64,
    pub game_tick: u64,
    pub chunk_count: u32,
    pub command_count: u32,
    pub entity_count: u32,
    pub unknown_section_count: usize,
}
```

### `SaveError`

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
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
    InvalidSelectedSlot { slot: u8 },
    StringTooLong { field: &'static str, len: usize, max: usize },
    EmptyKey { field: &'static str },
    TooManyChunks { count: usize, max: usize },
    DuplicateChunk { pos: ChunkPos },
    EmptyPalette,
    PaletteTooLarge { len: usize, max: usize },
    UnknownBlockKey { key: String },
    UnknownBlockStateId { id: BlockStateId },
    VarintOverflow,
    NonCanonicalVarint,
    TooManyRleRuns { count: usize, max: usize },
    ZeroRleRunLength,
    PaletteIndexOutOfBounds { index: u32, palette_len: usize },
    RleLengthMismatch { expected: usize, got: usize },
    TooManyCommandBlocks { count: usize, max: usize },
    DuplicateCommandPos { pos: [i32; 3] },
    TooManyEntities { count: usize, max: usize },
}
impl fmt::Display for SaveError { ... }
impl std::error::Error for SaveError {}
```

### Functions

```rust
pub fn save_world(
    world: &World,
    registry: &Registry,
    meta: &SaveMetadata,
    commands: &[CommandBlockSave],
    entities: &[EntitySave],
) -> Result<Vec<u8>, SaveError>;

pub fn load_world(bytes: &[u8], registry: &Registry) -> Result<LoadedSave, SaveError>;

pub fn inspect_header(bytes: &[u8]) -> Result<SaveInfo, SaveError>;

#[must_use]
pub fn crc32_ieee(data: &[u8]) -> u32;
```

- **Complexity:**
  - `save_world`: O(N_non_empty_sections × 4096 + N_chunks log N_chunks + N_commands log N_commands + N_entities + file_bytes).
  - `load_world`: O(N_non_empty_sections × 4096 + N_commands log N_commands + N_entities + file_bytes).
  - `inspect_header`: O(file_bytes) for CRC32 verification + O(1) header/count extraction per section; allocates zero `World`, `ChunkColumn`, or payload buffers.
- **Panics:** None of the public functions panic on any input.

### Usage Example

```rust
use zc_registry::{builtin, BlockStateId, Registry};
use zc_save::{
    inspect_header, load_world, save_world, CommandBlockSave, EntitySave, PlayerSave,
    SaveMetadata,
};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

let registry = Registry::builtin();
let mut world = World::new();
world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
world.set_block(BlockPos::new(2, 0, 3), builtin::STONE, &registry).unwrap();

let meta = SaveMetadata {
    seed: 42,
    day_ticks: 1000,
    game_tick: 5000,
    player: PlayerSave {
        feet: [2.5, 1.0, 3.5],
        velocity: [0.0, 0.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        hotbar: [builtin::STONE, BlockStateId::AIR, BlockStateId::AIR, BlockStateId::AIR,
                 BlockStateId::AIR, BlockStateId::AIR, BlockStateId::AIR, BlockStateId::AIR,
                 BlockStateId::AIR],
        health: 20.0,
    },
};

let bytes = save_world(&world, &registry, &meta, &[], &[]).unwrap();
let info = inspect_header(&bytes).unwrap();
assert_eq!(info.chunk_count, 1);
let loaded = load_world(&bytes, &registry).unwrap();
assert_eq!(loaded.world.world_hash(), world.world_hash());
```

## 5. Data Layout and Memory (Byte-Exact `ZCSAVE01` v1 Format Specification)

This section is the normative wire specification. A second independent implementation following this section produces byte-identical files.

### 5.1 Primitive Encodings

- **Fixed integers (`u8`, `u32`, `i32`, `u64`):** Little-endian two's complement.
- **Floating point (`f32`, `f64`):** IEEE-754 raw bit pattern (`to_bits()`) encoded as little-endian `u32` (4 B) or `u64` (8 B). Non-finite values (`NaN`, `+inf`, `-inf`) are illegal on both encode and decode (`SaveError::NonFiniteFloat`).
- **Boolean (`bool`):** 1 byte: `0x00` = `false`, `0x01` = `true`. Any byte `>= 0x02` is `SaveError::InvalidBool`.
- **String (`str`):** `byte_len: u32` (LE) followed by `byte_len` UTF-8 bytes. No NUL terminator.
- **Unsigned LEB128 varint (`varint_u32`):** 1 to 5 bytes, 7 payload bits per byte, MSB (`0x80`) = continuation flag, least-significant 7-bit group first.
  - 5th byte (`i == 4`) MUST satisfy `byte <= 0x0F` (otherwise `VarintOverflow`).
  - Canonical minimal encoding required: if `i > 0` and `byte == 0x00`, reject with `NonCanonicalVarint`.
- **IEEE 802.3 CRC32 (`crc32`):** Reflected polynomial `0xEDB88320`, init `0xFFFFFFFF`, final XOR `0xFFFFFFFF`, stored as little-endian `u32` (check vector: `crc32(b"123456789") == 0xCBF43926`).

### 5.2 Top-Level File Framing

| Offset | Size (B) | Field | Value / Notes |
|--------|----------|-------|---------------|
| `0` | `8` | `magic` | Exact ASCII bytes `5A 43 53 41 56 45 30 31` (`"ZCSAVE01"`) |
| `8` | `4` | `format_version` | `u32` LE = `1` (`01 00 00 00`) |
| `12` | variable | `sections[]` | Sequence of 4..=`MAX_SECTIONS` tagged section frames until exact EOF |

Each section frame:

| Field | Size (B) | Type | Notes |
|-------|----------|------|-------|
| `tag` | `4` | `u32` LE | `1` = METADATA, `2` = CHUNKS, `3` = COMMAND_BLOCKS, `4` = ENTITIES, other = unknown |
| `length` | `8` | `u64` LE | Exact byte length of `payload` only (`<= MAX_SECTION_BYTES`) |
| `payload` | `length` | `[u8; length]` | Section-specific payload |
| `crc32` | `4` | `u32` LE | IEEE CRC32 computed strictly over `payload` |

Canonical writers emit sections in tag order `1, 2, 3, 4`. Readers accept the 4 required sections in any order, reject duplicates (`DuplicateSection`) and missing required sections (`MissingSection`), skip unknown tags after validating bounds and CRC32, and reject any trailing bytes (`TrailingData` / `TrailingSectionData`).

### 5.3 Section `1`: `METADATA` Payload

| Order | Field | Wire Type | Size (B) | Constraints |
|-------|-------|-----------|----------|-------------|
| 1 | `seed` | `u64` | `8` | Any |
| 2 | `day_ticks` | `u64` | `8` | Any |
| 3 | `game_tick` | `u64` | `8` | Any |
| 4 | `player.feet[0..3]` | `3 × f64` | `24` | Finite |
| 5 | `player.velocity[0..3]` | `3 × f64` | `24` | Finite |
| 6 | `player.yaw` | `f64` | `8` | Finite |
| 7 | `player.pitch` | `f64` | `8` | Finite |
| 8 | `player.fly` | `bool` | `1` | `0x00` or `0x01` |
| 9 | `player.selected_slot` | `u8` | `1` | `0..=8` |
| 10 | `player.health` | `f32` | `4` | Finite |
| 11 | `player.hotbar[0..9]` | `9 × str` | variable | Non-empty UTF-8 registry keys, each `<= 256` B |

### 5.4 Section `2`: `CHUNKS` Payload

1. `chunk_count: u32` (`<= MAX_CHUNKS = 65_536`).
2. `chunk_count` chunk records (canonical writers sort ascending by `(chunk_x, chunk_z)`; duplicate `(x, z)` rejected on load):
   - `chunk_x: i32` (4 B)
   - `chunk_z: i32` (4 B)
   - For `section_y` in `0..16` (where `section_y = 0` covers `y = -64..=-49` and `section_y = 15` covers `y = 176..=191`):
     - `is_empty: bool` (1 B): `0x01` = all-air section (no further bytes for this section); `0x00` = non-empty section:
       - `palette_len: u32` (`1 <= palette_len <= 4096`)
       - `palette`: `palette_len` non-empty UTF-8 registry key strings (`<= 256` B each), ordered by **first occurrence in YZX scan order** on write.
       - `run_count: varint_u32` (`1 <= run_count <= 4096`)
       - `runs`: `run_count` pairs of `(run_len: varint_u32, palette_idx: varint_u32)` where `run_len >= 1`, `palette_idx < palette_len`, and `sum(run_len) == 4096`.
       - Cell index `idx` in `0..4096` maps to `zc-world` YZX coordinates:
         - `index = (y << 8) | (z << 4) | x`
         - `x = idx & 15`, `z = (idx >> 4) & 15`, `y = idx >> 8`.

### 5.5 Section `3`: `COMMAND_BLOCKS` Payload

1. `count: u32` (`<= MAX_COMMAND_BLOCKS = 65_536`).
2. `count` entries (canonical writers sort ascending by `[x, y, z]`; duplicate positions rejected on both save and load):
   - `pos_x: i32` (4 B)
   - `pos_y: i32` (4 B)
   - `pos_z: i32` (4 B)
   - `command: str` (`0 <= byte_len <= MAX_COMMAND_LEN = 4096`, UTF-8; empty string permitted).

### 5.6 Section `4`: `ENTITIES` Payload

1. `count: u32` (`<= MAX_ENTITIES = 65_536`).
2. `count` entries (caller order preserved):
   - `kind_key: str` (`1 <= byte_len <= MAX_KEY_LEN = 256`, UTF-8, e.g. `"zc:pig"`).
   - `feet: 3 × f64` (24 B, finite).
   - `yaw: f64` (8 B, finite).
   - `health: f32` (4 B, finite).

### 5.7 Memory & Allocation Rules

- Before allocating any `Vec` for chunks, palettes, commands, or entities, the decoder verifies both the hard cap (`MAX_*`) and `count * min_entry_bytes <= remaining_bytes`, capping initial `Vec::with_capacity` to prevent allocation amplification from tiny hostile inputs.
- Section decode reuses a single `palette: Vec<BlockStateId>` buffer across all chunks and sections.
- `encode_section` reuses its `palette_ids`, `palette_keys`, and `runs` buffers across all chunks and sections.

## 6. Errors and Edge Cases

- Every malformed input returns a typed `SaveError` variant; no `unwrap`/`expect`/indexing panics exist on untrusted data.
- `save_world` validates non-finite floats, `selected_slot < 9`, registered `BlockStateId`s, duplicate command positions, string caps, and count caps before returning bytes.
- A non-empty section whose RLE stream decodes exclusively to `"zc:air"` loads cleanly as a collapsed empty `ChunkSection`.
- `inspect_header` verifies magic, version, all section bounds and CRC32s, required section presence, and count caps without building a `World` or requiring a `&Registry`.

## 7. Testing

Total test suite: **17 tests** (`3` unit tests + `13` integration tests in `crates/zc-save/tests/save_tests.rs` + `1` crate doc-test in `src/lib.rs`), all passing:
- Unit tests: `crc32::tests::ieee_standard_check_vectors`, `varint::tests::roundtrip_boundaries`, `varint::tests::rejects_overlong_and_overflow`.
- Integration tests:
  - `roundtrip_all_124_builtins_negative_coords_empty_sections_and_world_hash` — multi-chunk world with negative coords, all 124 builtin states, empty sections, and empty chunk; asserts `world_hash()`, `meta`, `commands`, and `entities` equality.
  - `registry_key_identity_survives_reordered_session_ids` — verifies saves reload identically into a registry with different numeric `BlockStateId` assignments.
  - `light_arrays_are_not_saved_and_reset_to_zero_on_load` — verifies light is omitted and resets to uniform `0`.
  - `byte_determinism_double_save_and_insertion_order_independence` — verifies byte-identical double save and chunk/command insertion-order independence.
  - `inspect_header_counts_without_building_world` — verifies `SaveInfo` fields.
  - `corruption_matrix_magic_version_truncation_crc_and_trailing` — bad magic, bad versions, truncation at every header byte and section boundary, payload & CRC bit flips, trailing file garbage, trailing inner-section bytes.
  - `corruption_matrix_length_lies_and_caps_no_oom` — `u64::MAX`, `MAX_SECTION_BYTES + 1`, OOB lengths, untrusted `MAX_CHUNKS` in tiny payload, cap violations for chunks/commands/entities/command-len.
  - `corruption_matrix_unknown_key_duplicate_cmd_non_finite_rle_palette` — unknown block key, duplicate command pos (save & load), non-finite floats (save & load), RLE underrun/overrun/zero-len, palette index OOB.
  - `corruption_matrix_bool_utf8_slot_empty_palette_dup_chunk_and_hotbar_key` — invalid bool, invalid UTF-8, `selected_slot >= 9`, empty palette, duplicate chunk pos, unknown hotbar key.
  - `unknown_section_tags_skipped_and_section_cap_enforced` — forward-compat unknown section skipping, unknown section CRC verification, `MAX_SECTIONS` cap.
  - `duplicate_and_missing_sections_rejected` — duplicate and missing required sections.
  - `deterministic_fuzz_10k_mutations_never_panic` — 10,000 seeded mutations (bit flips, truncations, appends, valid-CRC inner payload mutations, 8-byte extreme overwrites, random splices) across both `load_world` and `inspect_header` with zero panics.
  - `terrain_fixture_5x5_size_is_compact` — verifies 5×5 terrain fixture RLE compactness and roundtrip hash.

### Benchmark (`crates/zc-save/examples/bench_save.rs`)

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`), against labelled `zc-registry`/`zc-world` test doubles:
- Workload: **5×5 chunks** (`25` chunks, `225` non-empty sections, deterministic hill terrain `y = -64..=74` with bedrock, stone, scattered single-block coal/iron/gold/diamond ores, dirt, sand/water basins, grass; `16` commands; `64` entities).
- Encoded size: **`320,093` bytes** (**`12,803.7` B/chunk**, **`1,422.6` B/non-empty section**; ~9.77% of raw 131,072 B/chunk uncompressed `u16` block storage).
- `save_world` (200 iters): **`2,180.022 ms`** total | **`10.900 ms/op`**
- `load_world` (200 iters): **`795.186 ms`** total | **`3.976 ms/op`**
- `inspect_header` (200 iters): **`151.510 ms`** total | **`0.758 ms/op`** (`757.6 µs/op`)

## 8. Known Limits and Extension Points

- **No stream compression in v1:** Sections are RLE-encoded only (zero external deps). Future v2 or a new compressed-chunk section tag can add zstd/deflate framing without breaking v1 parsers' unknown-section skipping.
- **Single-buffer API:** `save_world`/`load_world` operate on in-memory `Vec<u8>`/`&[u8]`. Native atomic-rename file storage and browser OPFS/IndexedDB adapters belong in a thin platform adapter layer (`zc-game` or a future `zc-save-io` module) calling `zc-save`.
- **Anvil / Minecraft import seam:** Per `docs/ARCHITECTURE.md`, Minecraft Java Anvil (`.mca`/NBT) import/export will live as a separate translation adapter in `zc-save` that maps `minecraft:<name>` + properties <-> `zc:*` keys and preserves unknown modded states in a per-chunk sidecar section (which can use a new tagged section in `ZCSAVE01`!).
- **Strict unknown-key rejection:** v1 rejects unknown block keys loudly rather than substituting placeholders; placeholder policy is deferred to the Anvil import stage.

## 9. Versioning

- **On-disk format:** `ZCSAVE01`, `FORMAT_VERSION = 1`.
- **Non-breaking forward extensions:** Adding new optional tagged sections (`tag >= 5`) — v1 readers validate their length and CRC32 and skip them cleanly.
- **Breaking format changes (require `FORMAT_VERSION` bump):** Changing magic, header layout, CRC32 polynomial/coverage, varint encoding, section tags `1..=4`, any existing section payload field order/types, or YZX cell scan order.
- **Breaking Rust API changes:** Removing or renaming public structs/fields/constants/functions, or changing `SaveError` variant payloads.
