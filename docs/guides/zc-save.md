# Library Guide: `zc-save`

## 1. Purpose and Non-Goals

`zc-save` owns the strict, versioned binary world persistence format (`ZCSAVE01` v1) for ZaCraftntion:
- Deterministic serialization (`save_world`) and hostile-input-safe deserialization (`load_world`) of `zc-world::World`, plain-data world/player metadata (`SaveMetadata`, `PlayerSave`), command blocks (`CommandBlockSave`), and plain-data entities (`EntitySave`).
- Lightweight header and count inspection (`inspect_header` -> `SaveInfo`) without constructing a `World`, requiring a `&Registry`, or decoding chunk/command/entity payloads.
- Hand-written, table-driven IEEE 802.3 CRC32 (`crc32_ieee`) and canonical unsigned LEB128 varint codecs.
- Registry-key-based block identity (per-section palettes and player hotbar stored as UTF-8 registry key strings, never raw session `u16` IDs).

`zc-save` deliberately does **not** own:
- World storage, heightmap rules, or `world_hash()` (`zc-world`).
- Block catalog definitions (`zc-registry`).
- Entity catalog membership (`zc-entities` — `zc-save` validates `<namespace>:<name>` syntax on `entity.kind_key`, while semantic entity-kind resolution belongs to the caller).
- Light propagation or relighting on load (`zc-lighting` — light arrays are intentionally omitted from v1 saves).
- Simulation ticks, entity respawning, or command execution (`zc-sim`, `zc-entities`, `zc-commands`).
- Replay recording or `.zcrep` delta streams (`zc-replay`).
- Filesystem I/O, durable atomic file replacement (`fsync` + rename), IndexedDB/OPFS browser storage adapters, stream compression (zstd/deflate), or Minecraft Anvil/NBT import-export (deferred to later stages).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — `BlockStateId`, `Registry` (key <-> ID lookup for section palettes and player hotbar).
  - `zc-world` — `World`, `ChunkColumn`, `ChunkSection`, `ChunkPos`, `SECTION_COUNT`, `SECTION_SIZE`, `SECTION_VOLUME`.
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Edition & portability: Rust edition `2021` (no `let`-chains), no OS, filesystem, thread, wall-clock, or GPU dependencies; `wasm32`-ready (pure `&[u8]` / `Vec<u8>` API).
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs`.

## 3. Concepts and Invariants

- **Byte-for-byte determinism:** Identical logical inputs (even chunks inserted in different `HashMap` orders, command blocks passed in different slice orders, or `-0.0` vs `+0.0` floats) always produce identical bytes:
  - Sections are emitted in canonical order: `METADATA (1)`, `CHUNKS (2)`, `COMMAND_BLOCKS (3)`, `ENTITIES (4)`.
  - Chunks are emitted in `world.sorted_chunk_positions()` ascending `(x, z)` order.
  - Per-section palettes are ordered by **first occurrence in canonical YZX scan order** (`idx = (y << 8) | (z << 4) | x` for `y = 0..16`, `z = 0..16`, `x = 0..16`, matching `zc_world::section_index(x, y, z)`).
  - RLE runs are maximal contiguous runs in YZX scan order (no two adjacent runs share a `palette_idx`).
  - Command blocks are sorted lexicographically by `pos: [i32; 3]` (`x`, then `y`, then `z`).
  - Entities are emitted in caller slice order (callers should pass deterministic ascending `EntityId` order from `zc_entities::EntityStore::snapshots()`).
  - Negative zero (`-0.0`) floats are canonicalized to `+0.0` on encode and normalized to `+0.0` on decode.
- **No raw session IDs on disk:** Both section palettes and `player.hotbar` are serialized strictly as length-prefixed UTF-8 registry key strings (`BlockDef::key`), never raw `u16` `BlockStateId` values. Saves remain valid even if block registration order changes across builds.
- **Fail loudly on unknown block keys:** v1 never substitutes air or a placeholder for an unrecognized key. Any unknown key in `player.hotbar` or a section palette returns `Err(SaveError::UnknownBlockKey { key })` identifying the first unknown key encountered.
- **Light is not saved (relight on load — `world_hash()` honesty):** Sky and block light nibble arrays are purely derived from block geometry and neighbor chunks. Omitting them saves up to 4 KiB per section (uncompressed) and prevents stale or tampered light from persisting across lighting-rule fixes. Loaded chunks have uniform `0` sky/block light, empty `dirty_sections`, and freshly recomputed heightmaps (`ChunkColumn::recompute_heightmaps`). **Note:** because `zc_world::World::world_hash()` hashes sky and block light in addition to blocks and heightmaps, a lit world's `world_hash()` will **differ** immediately after `load_world` until light is cleared to uniform `0` or identically recomputed via `zc-lighting`; callers must relight and mark chunks dirty for meshing after `load_world`.
- **Hostile-input safety & decompression-bomb defense:** Every untrusted length, section frame, string length, and entry count is validated against hard caps and remaining bytes *before* any heap allocation. Total non-empty sections across a save are capped at `MAX_NON_EMPTY_SECTIONS = 32_768` (bounding decoded block storage to `<= 256 MiB`, defeating small-file RLE memory bombs). All decoding and inspection paths are panic-free on arbitrary byte slices.
- **Forward compatibility:** Unknown section tags (any `tag` outside `1..=4`, including `0` and `>= 5`) are skipped by both `load_world` and `inspect_header` after verifying section length caps, remaining-byte bounds, total section count cap (`MAX_SECTIONS`), and the section's IEEE CRC32 checksum (which covers `tag || length || payload`). Duplicate unknown section tags are permitted up to `MAX_SECTIONS`. Trailing garbage after sections or unconsumed bytes inside any known section are errors.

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
pub const MAX_NON_EMPTY_SECTIONS: usize = 32_768;         // <= 256 MiB block storage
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
    NegativeHealth { field: &'static str },
    InvalidSelectedSlot { slot: u8 },
    StringTooLong { field: &'static str, len: usize, max: usize },
    EmptyKey { field: &'static str },
    InvalidKey { field: &'static str, key: String },
    TooManyChunks { count: usize, max: usize },
    TooManyNonEmptySections { count: usize, max: usize },
    DuplicateChunk { pos: ChunkPos },
    EmptyPalette,
    PaletteTooLarge { len: usize, max: usize },
    DuplicatePaletteEntry { key: String },
    UnusedPaletteEntry { index: usize },
    UnknownBlockKey { key: String },
    UnknownBlockStateId { id: BlockStateId },
    VarintOverflow,
    NonCanonicalVarint,
    TooManyRleRuns { count: usize, max: usize },
    ZeroRleRunLength,
    NonMinimalRleRun { index: u32 },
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
  - `inspect_header`: O(file_bytes) for CRC32 verification + O(1) metadata validation and count extraction per section; allocates zero `World`, `ChunkColumn`, or chunk/command/entity buffers.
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

This section is the normative wire specification. A second independent implementation following this section produces byte-identical files and matching accept/reject behavior.

### 5.1 Primitive Encodings

- **Fixed integers (`u8`, `u32`, `i32`, `u64`):** Little-endian two's complement.
- **Floating point (`f32`, `f64`):** IEEE-754 raw bit pattern (`to_bits()`) encoded as little-endian `u32` (4 B) or `u64` (8 B).
  - Non-finite values (`NaN`, `+inf`, `-inf`) are illegal on both encode and decode (`SaveError::NonFiniteFloat`).
  - **Negative zero canonicalization (R9 format decision):** Canonical writers MUST convert `-0.0` (`0x8000_0000` / `0x8000_0000_0000_0000`) to `+0.0` (`0x0000_0000` / `0x0000_0000_0000_0000`) before writing. Readers accept `-0.0` on the wire and normalize it to `+0.0`.
  - Finite subnormal values are permitted and preserved bit-for-bit.
- **Boolean (`bool`):** 1 byte: `0x00` = `false`, `0x01` = `true`. Any byte `>= 0x02` is `SaveError::InvalidBool`.
- **String (`str`):** `byte_len: u32` (LE) followed by `byte_len` UTF-8 bytes. No NUL terminator.
- **Namespaced key (`key`):** A `str` with `1 <= byte_len <= MAX_KEY_LEN (256)` matching `<namespace>:<name>` (split on the first `:`):
  - `namespace` is non-empty ASCII `[a-z0-9_.-]`.
  - `name` is non-empty ASCII `[a-z0-9_./-]`.
  - Empty strings return `EmptyKey`; strings `> 256` B return `StringTooLong`; malformed syntax returns `InvalidKey`.
- **Unsigned LEB128 varint (`varint_u32`):** 1 to 5 bytes, 7 payload bits per byte, MSB (`0x80`) = continuation flag, least-significant 7-bit group first.
  - 5th byte (`i == 4`) MUST satisfy `byte <= 0x0F` (otherwise `VarintOverflow`).
  - Canonical minimal encoding required: if `i > 0` and `byte == 0x00`, reject with `NonCanonicalVarint`.
- **IEEE 802.3 CRC32 (`crc32`):** Reflected polynomial `0xEDB88320`, init `0xFFFFFFFF`, final XOR `0xFFFFFFFF`, stored as little-endian `u32` (check vector: `crc32(b"123456789") == 0xCBF43926`).

### 5.2 Top-Level File Framing

Maximum total file length: `MAX_FILE_BYTES = 268_435_456` (256 MiB); files exceeding this return `FileTooLarge`.

| Offset | Size (B) | Field | Value / Notes |
|--------|----------|-------|---------------|
| `0` | `8` | `magic` | Exact ASCII bytes `5A 43 53 41 56 45 30 31` (`"ZCSAVE01"`) |
| `8` | `4` | `format_version` | `u32` LE = `1` (`01 00 00 00`) |
| `12` | variable | `sections[]` | Sequence of `4..=MAX_SECTIONS (64)` tagged section frames until exact EOF |

Each section frame:

| Field | Size (B) | Type | Notes |
|-------|----------|------|-------|
| `tag` | `4` | `u32` LE | `1` = METADATA, `2` = CHUNKS, `3` = COMMAND_BLOCKS, `4` = ENTITIES, any other value (`0` or `>= 5`) = unknown |
| `length` | `8` | `u64` LE | Exact byte length of `payload` only (`0 <= length <= MAX_SECTION_BYTES`) |
| `payload` | `length` | `[u8; length]` | Section-specific payload |
| `crc32` | `4` | `u32` LE | **R9 format decision:** IEEE CRC32 computed over the exact concatenation `tag (4 B LE) \|\| length (8 B LE) \|\| payload` |

Framing rules:
- Canonical writers emit sections in tag order `1, 2, 3, 4`.
- Readers accept the 4 required sections (`1..=4`) in any order, reject duplicate required tags (`DuplicateSection`) and missing required tags (`MissingSection`), and reject any file with `> MAX_SECTIONS (64)` total frames (`TooManySections`).
- Unknown section tags (`0` or `>= 5`) are skipped after validating `length <= MAX_SECTION_BYTES`, `length + 4 <= remaining`, and `crc32(tag || length || payload)`. Zero-length unknown payloads (`length == 0`) are permitted. Duplicate unknown tags are permitted up to `MAX_SECTIONS` total frames.
- If fewer than `16` bytes remain before EOF: return `TrailingData` if all 4 required sections have already been seen, otherwise `UnexpectedEof`.
- Unconsumed bytes inside any known section (`1..=4`) return `TrailingSectionData`.
- Note on streamable framing: because the 12-byte header has no top-level section count, cleanly removing an entire optional trailing unknown section at a frame boundary yields a valid 4-section file.

### 5.3 Section `1`: `METADATA` Payload

| Order | Field | Wire Type | Size (B) | Units & Constraints |
|-------|-------|-----------|----------|---------------------|
| 1 | `seed` | `u64` | `8` | World seed; any `u64` |
| 2 | `day_ticks` | `u64` | `8` | Time-of-day ticks; any `u64` (callers may wrap mod `24_000`) |
| 3 | `game_tick` | `u64` | `8` | Monotonic simulation tick; any `u64` |
| 4 | `player.feet[0..3]` | `3 × f64` | `24` | World blocks `[x, y, z]`; finite, `-0.0` canonicalized to `+0.0` |
| 5 | `player.velocity[0..3]` | `3 × f64` | `24` | World blocks/sec `[vx, vy, vz]`; finite, `-0.0` canonicalized |
| 6 | `player.yaw` | `f64` | `8` | Radians; any finite `f64` (no range wrap enforced by format) |
| 7 | `player.pitch` | `f64` | `8` | Radians; any finite `f64` (no range clamp enforced by format) |
| 8 | `player.fly` | `bool` | `1` | `0x00` or `0x01` |
| 9 | `player.selected_slot` | `u8` | `1` | `0..=8` (`InvalidSelectedSlot` if `>= 9`) |
| 10 | `player.health` | `f32` | `4` | Hit points; finite and `>= 0.0` (`NegativeHealth` if `< 0.0`; no upper cap) |
| 11 | `player.hotbar[0..9]` | `9 × key` | variable | 9 non-empty UTF-8 block registry keys (`<= 256` B each); must resolve in `Registry` on `load_world` (syntax-validated on `inspect_header`) |

### 5.4 Section `2`: `CHUNKS` Payload

1. `chunk_count: u32` (`<= MAX_CHUNKS = 65_536`).
2. `chunk_count` chunk records:
   - Canonical writers sort ascending by `(chunk_x, chunk_z)`.
   - Readers accept chunks in any order and reject duplicate `(chunk_x, chunk_z)` with `DuplicateChunk`.
   - Total non-empty sections (`is_empty == false`) across all chunks MUST be `<= MAX_NON_EMPTY_SECTIONS (32_768)` on both encode and decode (`TooManyNonEmptySections`).
   - Each chunk record:
     - `chunk_x: i32` (4 B) — full `i32::MIN..=i32::MAX` range permitted.
     - `chunk_z: i32` (4 B) — full `i32::MIN..=i32::MAX` range permitted.
     - For `section_y` in `0..16` (ascending: `section_y = 0` covers `y = -64..=-49`; `section_y = 15` covers `y = 176..=191`):
       - `is_empty: bool` (1 B): `0x01` = all-air section (no further bytes for this section); `0x00` = non-empty section:
         - `palette_len: u32` (`1 <= palette_len <= 4096`; `0` -> `EmptyPalette`, `> 4096` -> `PaletteTooLarge`).
         - `palette`: `palette_len` non-empty UTF-8 block registry key strings (`<= 256` B each):
           - Canonical writers order keys by **first occurrence in YZX scan order**.
           - Readers resolve every key in `Registry` (`UnknownBlockKey` on miss), reject duplicate resolved block states (`DuplicatePaletteEntry`), and reject unused palette entries (`UnusedPaletteEntry`). Readers accept any permutation of unique, used palette entries.
         - `run_count: varint_u32` (`1 <= run_count <= 4096`; `0` -> `RleLengthMismatch`, `> 4096` -> `TooManyRleRuns`).
         - `runs`: `run_count` pairs of `(run_len: varint_u32, palette_idx: varint_u32)`:
           - `run_len >= 1` (`ZeroRleRunLength` if `0`).
           - `palette_idx < palette_len` (`PaletteIndexOutOfBounds` otherwise).
           - Checked running sum MUST NOT exceed `4096` and final sum MUST equal `4096` (`RleLengthMismatch`).
           - Adjacent runs MUST NOT repeat the same `palette_idx` (`NonMinimalRleRun`).
         - Cell index `idx` in `0..4096` maps to `zc-world` YZX coordinates (`zc_world::section_index(x, y, z)`):
           - `index = (y << 8) | (z << 4) | x`
           - `x = idx & 15`, `z = (idx >> 4) & 15`, `y = idx >> 8`.
         - **All-air non-empty section edge case:** Canonical writers emit `is_empty = 0x01` for all-air sections. A reader encountering `is_empty = 0x00` with `palette = ["zc:air"]` and `runs = [(4096, 0)]` loads it cleanly as a collapsed empty `ChunkSection` (without allocating block storage).

### 5.5 Section `3`: `COMMAND_BLOCKS` Payload

1. `count: u32` (`<= MAX_COMMAND_BLOCKS = 65_536`).
2. `count` entries:
   - Canonical writers sort ascending lexicographically by `[x, y, z]` and reject duplicates (`DuplicateCommandPos`).
   - Readers accept entries in any order (preserving wire order in `LoadedSave::commands`) and reject duplicate `[x, y, z]` (`DuplicateCommandPos`).
   - Each entry:
     - `pos_x: i32` (4 B), `pos_y: i32` (4 B), `pos_z: i32` (4 B) — full `i32` range permitted.
     - `command: str` (`0 <= byte_len <= MAX_COMMAND_LEN = 4096`, UTF-8; empty string permitted).

### 5.6 Section `4`: `ENTITIES` Payload

1. `count: u32` (`<= MAX_ENTITIES = 65_536`).
2. `count` entries (caller/wire order preserved):
   - `kind_key: key` (`1 <= byte_len <= MAX_KEY_LEN = 256`, `<namespace>:<name>` lowercase ASCII, e.g. `"zc:pig"`). Note: `zc-save` enforces key syntax, not entity catalog membership.
   - `feet: 3 × f64` (24 B, world blocks, finite, `-0.0` canonicalized).
   - `yaw: f64` (8 B, radians, finite, `-0.0` canonicalized).
   - `health: f32` (4 B, hit points, finite and `>= 0.0`, `-0.0` canonicalized).

### 5.7 Memory & Allocation Rules

- Before allocating any `Vec` for chunks, palettes, commands, or entities, the decoder verifies both the hard cap (`MAX_*`) and `count * min_entry_bytes <= remaining_bytes` (using `checked_mul`), capping initial `Vec::with_capacity` to prevent allocation amplification from tiny hostile inputs.
- Total non-empty sections are capped at `MAX_NON_EMPTY_SECTIONS = 32_768`, strictly bounding decoded `ChunkSection` block storage to `<= 256 MiB`.
- `decode_section` and `decode_metadata` borrow key strings directly from the input slice (`Reader::read_str`) for zero-allocation `Registry::id_by_key` lookups (allocating `String` only on error paths).
- `decode_chunks` reuses a single `SectionDecodeScratch` (`palette`, `palette_seen`, `palette_used`) across all chunks and sections.
- `encode_chunks` reuses its `palette_ids`, `palette_keys`, and `runs` buffers across all chunks and sections.

## 6. Errors and Edge Cases

- Every malformed input returns a typed `SaveError` variant; no `unwrap`/`expect`/indexing panics exist on untrusted data.
- `save_world` validates non-finite floats, negative health, `selected_slot < 9`, registered `BlockStateId`s, valid `entity.kind_key` syntax, duplicate command positions, string caps, `MAX_NON_EMPTY_SECTIONS`, and count caps before returning bytes.
- `inspect_header` validates magic, version, all section bounds and CRC32s (`tag || length || payload`), required section presence, the entire `METADATA` section (including floats, health, bool, slot, 9 key-syntax-checked hotbar strings, and exact EOF), empty-section trailing bytes (`count == 0 && remaining != 0`), and chunk/command/entity count caps + minimum-entry bounds — without building a `World` or requiring a `&Registry`.

## 7. Testing

Total test suite: **28 tests** (`3` unit tests + `24` integration tests in `crates/zc-save/tests/save_tests.rs` + `1` crate doc-test in `src/lib.rs`), all passing against real `zc-registry` and `zc-world`:
- Unit tests: `crc32::tests::ieee_standard_check_vectors`, `varint::tests::roundtrip_boundaries`, `varint::tests::rejects_overlong_and_overflow`.
- Integration tests (13 baseline + 11 R9 hostile-review regression tests):
  - Roundtrip across all 124 builtins, negative coords, empty sections, empty chunk, asymmetric YZX cell-order proof, heightmap roundtrip, and light-reset `world_hash()` honesty.
  - Registry key identity across reordered session IDs, plus API misuse (unregistered `BlockStateId` in chunk/hotbar, loading into smaller registry).
  - Byte determinism (double save, insertion-order independence, `-0.0` canonicalization).
  - Exhaustive every-single-byte truncation across a full 4-section save and trailing unknown section.
  - CRC32 coverage of `tag || length || payload` for both known and unknown sections.
  - Out-of-order required sections and duplicate unknown section tags.
  - Strict RLE and palette canonicality rejections (non-minimal RLE runs, duplicate palette entries in both small and `> 32` palettes, unused palette entries, all-air non-empty collapse).
  - Decompression-bomb rejection (`~705 KiB` payload encoding `32,784 > MAX_NON_EMPTY_SECTIONS` non-empty sections).
  - Float edge cases (`-0.0`, subnormals, negative health, zero/large health, extreme finite yaw/pitch) and integer edge cases (`i32::MIN`/`i32::MAX` chunk and command coords, `u64::MAX` seed/ticks, `selected_slot` boundaries).
  - Key identity validation on `entity.kind_key` (empty, oversized, malformed syntax on both save and load).
  - `inspect_header` rejection of truncated `METADATA` and padded empty sections.
  - 10,000-iteration deterministic mutation fuzzer across both `load_world` and `inspect_header` with zero panics.

### Benchmark (`crates/zc-save/examples/bench_save.rs`)

Measured in `--release` on sandbox VM (`rustc 1.100.1`), against the real `zc-registry` and `zc-world` crates:
- Workload: **5×5 chunks** (`25` chunks, `225` non-empty sections, deterministic hill terrain `y = -64..=74` with bedrock, stone, scattered single-block coal/iron/gold/diamond ores, dirt, sand/water basins, grass; `16` commands; `64` entities).
- Encoded size: **`320,093` bytes** (**`12,803.7` B/chunk**, **`1,422.6` B/non-empty section**; ~9.77% of raw 131,072 B/chunk uncompressed `u16` block storage).
- World hash: `0x161940044f574bfd`.
- `save_world` (200 iters): **`1,974.291 ms`** total | **`9.871 ms/op`**
- `load_world` (200 iters): **`712.993 ms`** total | **`3.565 ms/op`**
- `inspect_header` (200 iters): **`131.251 ms`** total | **`0.656 ms/op`** (`656.3 µs/op`)

## 8. Known Limits and Extension Points

- **No stream compression in v1:** Sections are RLE-encoded only (zero external deps). Future v2 or a new compressed-chunk section tag can add zstd/deflate framing without breaking v1 parsers' unknown-section skipping.
- **Single-buffer API:** `save_world`/`load_world` operate on in-memory `Vec<u8>`/`&[u8]`. Durable native atomic-rename file storage (temp file + `sync_all` + rename + dir sync + pre-read size check) and browser OPFS/IndexedDB adapters belong in a thin platform adapter layer (`zc-game` or `zc-save-io`) calling `zc-save`.
- **Anvil / Minecraft import seam:** Per `docs/ARCHITECTURE.md`, Minecraft Java Anvil (`.mca`/NBT) import/export will live as a separate translation adapter in `zc-save` that maps `minecraft:<name>` + properties <-> `zc:*` keys and preserves unknown modded states in a per-chunk sidecar section (which can use a new tagged section in `ZCSAVE01`).
- **Strict unknown-key rejection:** v1 rejects unknown block keys loudly rather than substituting placeholders; placeholder policy is deferred to the Anvil import stage.

## 9. Versioning & R9 Format Decisions

- **On-disk format:** `ZCSAVE01`, `FORMAT_VERSION = 1`.
- **R9 pre-release v1 byte-change decisions** (applied before any v1 saves exist):
  1. **Section CRC32 coverage extended to `tag (4 B LE) || length (8 B LE) || payload`:** Previously covered `payload` only, which left unknown section tags completely unprotected against bit flips and caused required-section tag corruption to be misreported as `MissingSection`. Covering `tag || length || payload` closes this integrity gap with zero extra bytes on disk.
  2. **Negative zero (`-0.0`) float canonicalization to `+0.0`:** Ensures `PartialEq`-equal `SaveMetadata`/`EntitySave` structs always serialize to identical bytes, matching `zc-registry`'s `-0.0 -> 0.0` convention.
- **Non-breaking forward extensions:** Adding new optional tagged sections (`tag >= 5`) — v1 readers validate their length and CRC32 and skip them cleanly.
- **Breaking format changes (require `FORMAT_VERSION` bump):** Changing magic, header layout, CRC32 polynomial/coverage, varint encoding, section tags `1..=4`, any existing section payload field order/types, or YZX cell scan order.
- **Breaking Rust API changes:** Removing or renaming public structs/fields/constants/functions, or changing `SaveError` variant payloads.
