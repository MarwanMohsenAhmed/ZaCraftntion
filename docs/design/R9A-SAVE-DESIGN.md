# R9a Design Note: `zc-save` (`ZCSAVE01` v1)

## 1. Threat Model & Roast-First Design Posture

`zc-save` is the first persistence boundary in ZaCraftntion and will be roasted strictly before `zc-replay` builds on it. Every input `&[u8]` to `load_world` and `inspect_header` is treated as hostile, untrusted data:
- **No OOM amplification:** Untrusted counts (`chunk_count`, `palette_len`, `run_count`, `command_count`, `entity_count`, `string_len`) are checked against both hard `MAX_*` caps AND `count * min_entry_bytes <= remaining_bytes` before any `Vec` or `String` allocation, with initial `Vec::with_capacity` further bounded.
- **No silent corruption:** Every section payload is protected by a hand-written table-driven IEEE 802.3 CRC32 (`0xEDB88320`). Both known and unknown sections have their CRC32 verified.
- **No panics:** Zero `unwrap`/`expect`/unchecked slice indexing on untrusted input; all arithmetic on untrusted lengths uses `checked_add`/`checked_mul`/`usize::try_from`.
- **No malleability:** Booleans must be `0x00` or `0x01`, varints must be canonical minimal unsigned LEB128 (rejecting overlong sequences like `[0x80, 0x00]`), floats must be finite, trailing bytes after sections or inside sections are rejected.

## 2. Key Design Decisions & Trade-Offs

### 2.1 Palette Ordering: First-Occurrence in YZX Scan Order
- **Options considered:** (A) Lexicographically sorted keys vs. (B) First-occurrence in canonical YZX scan order (`idx = (y << 8) | (z << 4) | x`).
- **Decision:** **(B) First-occurrence in YZX scan order.**
- **Rationale:** Strictly deterministic (independent of `HashMap` bucket order or registry IDs), single-pass O(4096) without sorting palette strings, and naturally assigns palette index `0` (1-byte varint) to the bottom-layer block (typically bedrock/stone/air) which dominates horizontal layers.

### 2.2 Explicit `run_count` Before RLE Pairs
- **Options considered:** (A) Implicit termination when `sum(run_len) == 4096` vs. (B) Explicit `run_count: varint_u32` (`1..=4096`) prefix before `(run_len, palette_idx)` pairs.
- **Decision:** **(B) Explicit `run_count` prefix.**
- **Rationale:** Costs only 1–2 bytes per non-empty section, allows pre-validating `run_count * 2 <= remaining_bytes` before looping, and makes both RLE underrun (`sum < 4096`) and RLE overrun (`sum > 4096`) fail immediately at the exact offending section rather than desynchronizing into subsequent sections.

### 2.3 Light Arrays Omitted (Relight on Load)
- **Decision:** Sky and block light nibble arrays are NOT stored in v1.
- **Rationale:** Light is purely derived from block geometry and neighbor chunks. Storing light would add up to 4 KiB/section (uncompressed) and risk persisting stale or tampered lighting across `zc-lighting` algorithm updates. On load, `zc-world` initializes uniform `0` light with zero heap allocation and recomputes heightmaps; `zc-lighting` relights loaded chunks deterministically.

### 2.4 Unknown Section Skipping with CRC32 Verification
- **Decision:** Unknown section tags (`tag` not in `1..=4`) are skipped for forward compatibility ONLY if `section_count <= MAX_SECTIONS`, `length <= MAX_SECTION_BYTES`, `length + 4 <= remaining`, and `crc32_ieee(payload) == crc32`.
- **Rationale:** Enables future non-breaking optional sections (e.g., biome palettes, Minecraft Anvil unknown-block sidecars, structure metadata) while still detecting bit-rot or length-lie attacks in unknown sections.

### 2.5 Hotbar & Palette Identity via Registry Key Strings
- **Decision:** `PlayerSave::hotbar` is typed as `[BlockStateId; 9]` in Rust and serialized on disk as 9 length-prefixed UTF-8 registry key strings (`"zc:stone"`, `"zc:air"`, etc.), matching per-section palettes.
- **Rationale:** Raw session `u16` IDs break saves whenever block registration order changes. Unknown keys fail loudly (`SaveError::UnknownBlockKey`) in v1; placeholder mapping is explicitly deferred to the Minecraft Anvil import stage.

## 3. Extension Seams (Deferred Beyond R9a)

1. **Stream/Section Compression:** Zero external deps in R9a means RLE + palette only. Future stages can either introduce a compressed section tag or wrap the v1 byte stream in an outer zstd/deflate envelope.
2. **Minecraft Anvil (`.mca`/NBT) Import/Export Seam:** Will live as an adapter module inside `zc-save` translating `minecraft:<name>` + properties <-> `zc:*` keys, storing unknown modded block metadata in a dedicated tagged sidecar section (forward-compatible with v1 framing).
3. **Storage Adapters:** Native atomic file write/rename and browser OPFS/IndexedDB storage sit cleanly outside `zc-save`'s pure `&[u8]`/`Vec<u8>` core.
