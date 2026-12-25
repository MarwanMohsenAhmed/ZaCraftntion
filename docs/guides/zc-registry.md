# Library Guide: `zc-registry`

## 1. Purpose and Non-Goals

`zc-registry` defines the immutable block state catalog for ZaCraftntion. It owns:
- `BlockStateId` (`u16` newtype with `AIR = 0`).
- Static block metadata (`BlockDef`, `RenderLayer`, `BlockShape`, `ToolTag`, `face_mask`).
- Build-once, read-many `Registry` construction (`RegistryBuilder` -> `Registry`) with validation and O(1) ID/key lookups.
- The built-in 124-state seed set (`Registry::builtin()` and `builtin::*` constants).

`zc-registry` deliberately does **not** own:
- World storage, coordinates, chunks, or light arrays (`zc-world`).
- Light propagation algorithms (`zc-lighting`).
- Meshing, textures, UV atlases, or GPU state (`zc-meshing`, `zc-render`).
- Dynamic blockstate property permutations, block entities, or item definitions (deferred to later stages).
- On-disk palette serialization (`zc-save`, `zc-replay`).

## 2. Dependencies

- Internal crate dependencies: **none**.
- External crate dependencies: **none** (`std` only, including dev/tests).
- Platform portability: compiles on native targets and `wasm32` without OS, filesystem, thread, or GPU APIs.
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs` as well as via workspace lints.

## 3. Concepts and Invariants

- **Reserved air ID:** `BlockStateId::AIR` (`0`) is always pre-registered at index `0` with key `"zc:air"` in every `RegistryBuilder` and `Registry`. Callers cannot overwrite or duplicate `"zc:air"`.
- **Sequential, dense IDs:** Each successful `RegistryBuilder::register` assigns the next contiguous `u16` starting at `1`. Valid IDs always form the dense range `0..registry.len()`, up to `65_536` states (`0..=u16::MAX`).
- **Immutability after freeze:** `RegistryBuilder::build(self)` consumes the builder and returns an immutable `Registry`. IDs cannot be added, removed, or reordered afterward, keeping `BlockStateId` values stable for the entire session and replay.
- **Namespaced keys:** Keys use `"<namespace>:<name>"` (`"zc:stone"`, etc.). Keys are `&'static str`, unique, non-empty, and validated to contain exactly one `:` with lowercase ASCII `[a-z0-9_.-]` for the namespace and `[a-z0-9_./-]` for the name.
- **Light property bounds:** `opacity` and `emission` are validated to `0..=15` (`MAX_LIGHT_LEVEL`). `face_occlusion` is validated to the lower 6 bits (`face_mask::ALL = 0b0011_1111`).
- **Face bit order:** Bits `0..6` of `face_occlusion` correspond to `+Y`, `-Y`, `+Z`, `-Z`, `+X`, `-X` and match `zc_world::Direction::face_mask()`.
- **Hardness convention:** `hardness >= 0.0` indicates a breakable block (`-0.0` is canonicalized to `+0.0` on registration); `hardness == -1.0` indicates an unbreakable block (e.g. `zc:bedrock`, `zc:air`). `NaN`, `±inf`, and other negative values are rejected.
- **Heightmap predicates:**
  - `BlockDef::is_motion_blocking()` is `self.has_collision || matches!(self.render_layer, RenderLayer::Fluid)`.
  - `BlockDef::is_light_blocking()` is `self.opacity > 0 || self.face_occlusion != 0`.
- **Deterministic iteration:** `Registry::iter()` always yields `(BlockStateId, &BlockDef)` in strictly ascending ID order `0..len()` (and supports `.rev()` via `DoubleEndedIterator`).

## 4. Public API Reference

### Constants and Modules

```rust
pub const MAX_LIGHT_LEVEL: u8 = 15;

pub mod face_mask {
    pub const NONE: u8 = 0;
    pub const POS_Y: u8 = 1 << 0;
    pub const NEG_Y: u8 = 1 << 1;
    pub const POS_Z: u8 = 1 << 2;
    pub const NEG_Z: u8 = 1 << 3;
    pub const POS_X: u8 = 1 << 4;
    pub const NEG_X: u8 = 1 << 5;
    pub const ALL: u8 = POS_Y | NEG_Y | POS_Z | NEG_Z | POS_X | NEG_X;
}
```

### `BlockStateId`

```rust
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockStateId(u16);

impl BlockStateId {
    pub const AIR: Self = Self(0);
    pub const fn new(raw: u16) -> Self;
    pub const fn get(self) -> u16;
    pub const fn is_air(self) -> bool;
}
impl fmt::Display for BlockStateId { ... }
```
- **Complexity:** O(1), `const fn`.
- **Errors/Panics:** Never fails or panics. `new(raw)` does not validate membership in any `Registry`; validation happens at `Registry::get` / `World::set_block`.

### `RenderLayer`, `BlockShape`, `ToolTag`

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RenderLayer {
    Opaque,
    Cutout,
    Translucent,
    Fluid,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BlockShape {
    Empty,
    FullCube,
    SlabBottom,
    SlabTop,
    NonFull,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ToolTag {
    None,
    Pickaxe,
    Shovel,
    Axe,
    Hoe,
    Shears,
}
```
- `ToolTag` is an enum rather than `&'static str` so downstream gameplay systems get exhaustive matching, 1-byte storage, and zero string comparisons.

### `BlockDef`

```rust
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BlockDef {
    pub key: &'static str,
    pub opacity: u8,
    pub emission: u8,
    pub face_occlusion: u8,
    pub render_layer: RenderLayer,
    pub shape: BlockShape,
    pub has_collision: bool,
    pub hardness: f32,
    pub tool: ToolTag,
}

impl BlockDef {
    pub const fn is_full_cube(&self) -> bool;
    pub const fn is_breakable(&self) -> bool;
    pub const fn is_motion_blocking(&self) -> bool;
    pub const fn is_light_blocking(&self) -> bool;
    pub const fn occludes_face(&self, mask: u8) -> bool;
}
```
- `occludes_face(mask)` returns `true` iff `mask != 0 && (self.face_occlusion & mask) == mask`.

### `RegistryError`

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum RegistryError {
    EmptyKey,
    InvalidKey(&'static str),
    DuplicateKey(&'static str),
    OpacityOutOfRange { key: &'static str, value: u8 },
    EmissionOutOfRange { key: &'static str, value: u8 },
    InvalidFaceOcclusion { key: &'static str, mask: u8 },
    InvalidHardness { key: &'static str, value: f32 },
    CapacityExceeded,
}
impl fmt::Display for RegistryError { ... }
impl std::error::Error for RegistryError {}
```

### `RegistryBuilder`

```rust
#[derive(Clone, Debug)]
pub struct RegistryBuilder { /* private */ }

impl RegistryBuilder {
    pub fn new() -> Self;
    pub fn register(&mut self, def: BlockDef) -> Result<BlockStateId, RegistryError>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn build(self) -> Registry;
}
impl Default for RegistryBuilder { ... }
```
- `register`: O(1) amortized. Validates all fields before mutating internal storage; on `Err`, the builder is unchanged. Canonicalizes `-0.0` hardness to `+0.0`. Never panics.

### `Registry`

```rust
#[derive(Clone, Debug)]
pub struct Registry { /* private */ }

impl Registry {
    pub fn builder() -> RegistryBuilder;
    pub fn builtin() -> Self;
    pub fn get(&self, id: BlockStateId) -> Option<&BlockDef>;
    pub fn contains_id(&self, id: BlockStateId) -> bool;
    pub fn id_by_key(&self, key: &str) -> Option<BlockStateId>;
    pub fn get_by_key(&self, key: &str) -> Option<(BlockStateId, &BlockDef)>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn iter(
        &self,
    ) -> impl ExactSizeIterator<Item = (BlockStateId, &BlockDef)> + DoubleEndedIterator + FusedIterator;
}
```
- `get` / `contains_id`: O(1) direct slice index.
- `id_by_key` / `get_by_key`: O(1) expected (`HashMap`).
- `iter`: O(N) in ascending `BlockStateId` order, supporting exact length and reverse iteration.

### `builtin` Module

```rust
pub mod builtin {
    pub const BUILTIN_COUNT: usize = 124;
    pub const AIR: BlockStateId;             // 0  "zc:air"
    pub const STONE: BlockStateId;           // 1  "zc:stone"
    pub const DIRT: BlockStateId;            // 2  "zc:dirt"
    pub const GRASS_BLOCK: BlockStateId;     // 3  "zc:grass_block"
    pub const SAND: BlockStateId;            // 4  "zc:sand"
    pub const GRAVEL: BlockStateId;          // 5  "zc:gravel"
    pub const BEDROCK: BlockStateId;         // 6  "zc:bedrock"
    pub const COBBLESTONE: BlockStateId;     // 7  "zc:cobblestone"
    pub const OAK_LOG: BlockStateId;         // 8  "zc:oak_log"
    pub const OAK_LEAVES: BlockStateId;      // 9  "zc:oak_leaves"
    pub const OAK_PLANKS: BlockStateId;      // 10 "zc:oak_planks"
    pub const GLASS: BlockStateId;           // 11 "zc:glass"
    pub const WATER: BlockStateId;           // 12 "zc:water"
    pub const LAVA: BlockStateId;            // 13 "zc:lava"
    pub const COAL_ORE: BlockStateId;        // 14 "zc:coal_ore"
    pub const IRON_ORE: BlockStateId;        // 15 "zc:iron_ore"
    pub const GOLD_ORE: BlockStateId;        // 16 "zc:gold_ore"
    pub const DIAMOND_ORE: BlockStateId;     // 17 "zc:diamond_ore"
    pub const TORCH: BlockStateId;           // 18 "zc:torch"
    pub const LANTERN: BlockStateId;         // 19 "zc:lantern"
    pub const GLOWSTONE: BlockStateId;       // 20 "zc:glowstone"
    pub const OAK_SLAB_BOTTOM: BlockStateId; // 21 "zc:oak_slab_bottom"
    pub const OAK_SLAB_TOP: BlockStateId;    // 22 "zc:oak_slab_top"
    pub const REDSTONE_LAMP: BlockStateId;   // 23 "zc:redstone_lamp"
    pub const REDSTONE_LAMP_LIT: BlockStateId; // 24 "zc:redstone_lamp_lit"
    pub const WATER_LEVEL_7: BlockStateId;   // 25 "zc:water_level_7"
    pub const WATER_LEVEL_6: BlockStateId;   // 26 "zc:water_level_6"
    pub const WATER_LEVEL_5: BlockStateId;   // 27 "zc:water_level_5"
    pub const WATER_LEVEL_4: BlockStateId;   // 28 "zc:water_level_4"
    pub const WATER_LEVEL_3: BlockStateId;   // 29 "zc:water_level_3"
    pub const WATER_LEVEL_2: BlockStateId;   // 30 "zc:water_level_2"
    pub const WATER_LEVEL_1: BlockStateId;   // 31 "zc:water_level_1"
    pub const LAVA_LEVEL_3: BlockStateId;    // 32 "zc:lava_level_3"
    pub const LAVA_LEVEL_2: BlockStateId;    // 33 "zc:lava_level_2"
    pub const LAVA_LEVEL_1: BlockStateId;    // 34 "zc:lava_level_1"
    pub const OBSIDIAN: BlockStateId;        // 35 "zc:obsidian" (hardness 50, pickaxe)
    pub const REDSTONE_WIRE_0: BlockStateId; // 36..=51 "zc:redstone_wire_0..15"
    pub const REDSTONE_WIRE_15: BlockStateId;
    pub const REDSTONE_TORCH: BlockStateId;  // 52 lit, emission 7
    pub const REDSTONE_TORCH_OFF: BlockStateId; // 53
    pub const LEVER_OFF: BlockStateId;       // 54 (no orientation R6b)
    pub const LEVER_ON: BlockStateId;        // 55
    pub const TNT: BlockStateId;             // 56
    pub const TNT_PRIMED: BlockStateId;      // 57
    pub const PISTON_BASE_FIRST: BlockStateId; // 58..=81 normal/sticky x retracted/extended x facing 0..5 (Up,Down,South,North,East,West)
    pub const PISTON_HEAD_FIRST: BlockStateId; // 82..=87 by facing
    pub const fn piston_state(sticky: bool, extended: bool, facing: u8) -> Option<BlockStateId>;
    pub const fn is_piston_base(id: BlockStateId) -> bool;
    pub const fn piston_facing(id: BlockStateId) -> Option<u8>;
    pub const fn piston_is_sticky(id: BlockStateId) -> bool;
    pub const fn piston_is_extended(id: BlockStateId) -> bool;
    pub const fn piston_head_state(facing: u8) -> Option<BlockStateId>;
    pub const fn is_piston_head(id: BlockStateId) -> bool;
    pub const COMMAND_BLOCK_FIRST: BlockStateId; // 88..=123 kind x powered x facing
    pub const COMMAND_KIND_IMPULSE: u8 = 0;
    pub const COMMAND_KIND_CHAIN: u8 = 1;
    pub const COMMAND_KIND_REPEAT: u8 = 2;
    pub const fn command_block_state(kind: u8, powered: bool, facing: u8) -> Option<BlockStateId>;
    pub const fn is_command_block(id: BlockStateId) -> bool;
    pub const fn command_block_kind(id: BlockStateId) -> Option<u8>;
    pub const fn command_block_powered(id: BlockStateId) -> bool;
    pub const fn command_block_facing(id: BlockStateId) -> Option<u8>;
    pub const fn redstone_wire_power(id: BlockStateId) -> Option<u8>;
    pub const fn redstone_wire_state(power: u8) -> Option<BlockStateId>;
    pub const fn is_redstone_wire(id: BlockStateId) -> bool;

    pub enum FluidKind { Water, Lava }
    pub const FLUID_SOURCE_LEVEL: u8 = 8;
    pub const fn fluid_kind(id: BlockStateId) -> Option<FluidKind>;
    pub const fn fluid_level(id: BlockStateId) -> Option<u8>; // 8 source, 7..=1 flowing
    pub const fn fluid_state(kind: FluidKind, level: u8) -> Option<BlockStateId>;
    pub const fn is_fluid_source(id: BlockStateId) -> bool;
}
```

#### Built-in Property Notes (Explicit Assumptions)
- `zc:air`: `opacity = 0`, `emission = 0`, `face_occlusion = NONE`, `render_layer = Opaque` (by convention; never meshed), `shape = Empty`, `has_collision = false`, `hardness = -1.0` (`is_breakable() = false`), `tool = ToolTag::None`.
- `zc:water`: `opacity = 1` (matches modern Minecraft Java 1.14+ where water attenuates sky light by 1 per block; older editions used 3), `hardness = 100.0`, `has_collision = false`, `is_motion_blocking() = true`. Gameplay mining checks must filter `render_layer != RenderLayer::Fluid` rather than relying solely on `is_breakable()`.
- `zc:lava`: `opacity = 15`, `emission = 15`, `face_occlusion = NONE`, `hardness = 100.0`, `has_collision = false`, `is_motion_blocking() = true`. Same mining caveat as water.
- Flowing fluids (R6a): level scale `8` = source, `7..=1` = flowing strength. Water exists at every level 7..=1 (decays 1 per horizontal cell); lava only at 3, 2, 1 (decays 2 per cell, spreads less). Flow states share their source's properties exactly; only the id/level differs. Consumers must classify fluids via `builtin::fluid_kind` / `fluid_level` / `fluid_state`, never by key string or hardcoded source ids. Custom-registry fluids have no builtin identity (`fluid_kind` returns `None`).
- `zc:oak_leaves`: `opacity = 1`, `face_occlusion = NONE`, `render_layer = Cutout`, `tool = ToolTag::Hoe`.
- `zc:oak_slab_bottom` / `zc:oak_slab_top`: `opacity = 0`, `face_occlusion = NEG_Y` / `POS_Y` respectively (light passes horizontally and from the open half, while the solid face occludes light).
- `zc:lantern`: `emission = 15`, `has_collision = true`, `shape = BlockShape::NonFull`, `hardness = 3.5`.
- `zc:torch`: `emission = 14`, `has_collision = false`, `shape = BlockShape::NonFull`, `hardness = 0.0`.

### Usage Example

```rust
use zc_registry::{builtin, face_mask, BlockDef, BlockShape, Registry, RenderLayer, ToolTag};

let reg = Registry::builtin();
let torch = reg.get(builtin::TORCH).unwrap();
assert_eq!(torch.emission, 14);

let mut builder = Registry::builder();
let custom_id = builder.register(BlockDef {
    key: "zc:obsidian",
    opacity: 15,
    emission: 0,
    face_occlusion: face_mask::ALL,
    render_layer: RenderLayer::Opaque,
    shape: BlockShape::FullCube,
    has_collision: true,
    hardness: 50.0,
    tool: ToolTag::Pickaxe,
}).unwrap();
let custom_reg = builder.build();
assert_eq!(custom_reg.id_by_key("zc:obsidian"), Some(custom_id));
```

## 5. Data Layout and Memory

Measured and test-enforced sizes on `x86_64` Linux (`rustc 1.100.1`):
- `BlockStateId`: **2 bytes** (`#[repr(transparent)]` over `u16`).
- `RenderLayer`, `BlockShape`, `ToolTag`: **1 byte** each.
- `BlockDef`: **32 bytes** (`&'static str` = 16 B, `f32` = 4 B, seven 1-byte fields + 5 B padding).
- `Registry`: **64 bytes** inline + `defs` (`Box<[BlockDef]>`, 32 B × `len`) + `by_key` (`HashMap<&'static str, BlockStateId>`). For `Registry::builtin()` (124 states), `defs` is 3968 bytes and fits in L1 cache.
- Hot-path rule: downstream loops (`zc-lighting`, `zc-meshing`, `zc-world`) must look up properties by `BlockStateId` via `Registry::get` (single bounds-checked slice index, zero hashing or allocation), never by string key.

## 6. Errors and Edge Cases

- `RegistryBuilder::register` rejects empty keys (`EmptyKey`), malformed keys not matching `<namespace>:<name>` (`InvalidKey`), duplicate keys including `"zc:air"` (`DuplicateKey`), `opacity > 15`, `emission > 15`, `face_occlusion` bits outside `0..6`, invalid `hardness` (`NaN`, `±inf`, `< 0.0` other than `-1.0`), and capacity beyond `65_536` states (`0..=u16::MAX`).
- `-0.0` hardness is canonicalized to `+0.0` on registration.
- `Registry::get(id)` returns `None` for any `usize::from(id.get()) >= registry.len()`. Callers must handle `None` or validate IDs at world boundaries.
- `Registry::is_empty()` is always `false` because air is pre-registered.

## 7. Testing

Unit tests in `crates/zc-registry/src/lib.rs` (13 unit tests + 1 doc-test, all passing):
- `air_is_pre_registered_at_zero` — pins down air at ID `0`, `"zc:air"`, opacity/emission `0`, `Opaque` layer, `Empty` shape, unbreakable (`-1.0`), non-blocking predicates.
- `sequential_ids_and_lookup_agreement` — verifies sequential ID assignment `1, 2, 3`, `iter()` order, and exact agreement between `get`, `id_by_key`, and `get_by_key`.
- `rejects_duplicate_key_and_preserves_state` — verifies `"zc:air"` and user duplicate keys fail with `DuplicateKey` without mutating builder length.
- `rejects_invalid_properties` — verifies `EmptyKey`, `OpacityOutOfRange`, `EmissionOutOfRange`, `InvalidFaceOcclusion`, and `InvalidHardness` (`-2.0`, `NaN`).
- `builtin_covers_property_space_and_matches_constants` — verifies all 124 built-in states match `Registry::builtin()` keys and validates emission, translucency, cutout, fluid, slab face occlusion, and unbreakable bedrock.
- `rejects_malformed_keys_and_accepts_valid_namespaced_keys` — verifies `InvalidKey` for missing colon, empty parts, uppercase, whitespace, and control characters, while accepting valid `<namespace>:<name>` keys.
- `hardness_edge_cases_and_negative_zero_canonicalization` — verifies `±inf` and negative values near `0.0` / `-1.0` are rejected, and `-0.0` is canonicalized to `+0.0`.
- `face_occlusion_validation_and_predicate_edge_cases` — verifies invalid high bits (`0x80`, `0xC0`, `0xFF`) are rejected and tests `occludes_face` on `NONE`, `ALL`, multi-bit masks, and invalid masks.
- `predicates_across_block_categories` — verifies `is_full_cube`, `is_breakable`, `is_motion_blocking`, and `is_light_blocking` across stone, glass, leaves, slabs, torch, and lava.
- `lookups_contains_id_builder_default_and_iter_bounds` — verifies `RegistryBuilder::default`, `is_empty`, `contains_id`, missing ID/key lookups, `ExactSizeIterator::len`, and `DoubleEndedIterator::rev`.
- `block_state_id_traits_and_error_display` — verifies `BlockStateId` traits (`Default`, `Display`, `Ord`, `Hash`) and `Display` + `Error` for all `RegistryError` variants.
- `capacity_allows_all_65536_u16_ids_then_rejects` — verifies `BlockStateId(65_535)` is accepted as the 65,536th state and the 65,537th fails with `CapacityExceeded`.
- `type_sizes_match_documented_layout` — pins down `size_of` for `BlockStateId`, `RenderLayer`, `BlockShape`, `ToolTag`, `BlockDef`, and `Registry`.
- Crate-level doc-test in `src/lib.rs` — exercises `Registry::builtin()` and custom `Registry::builder()` registration.

## 8. Known Limits and Extension Points

- **Static keys only (`&'static str`):** Sufficient for compiled-in blocks; runtime data-pack loading and unknown-block Minecraft import placeholders in a future stage will require owned/interned keys (e.g. `Box<str>` or a string arena).
- **No combinatorial blockstate properties:** Directional/lit/half variants are registered as explicit flat states (`zc:oak_slab_bottom`, `zc:oak_slab_top`, `zc:redstone_lamp`, `zc:redstone_lamp_lit`). A future `zc-registry` extension can add a property-map layer on top while keeping `BlockStateId` as the flat `u16` runtime key.
- **Next-stage hooks (`zc-lighting`):** `zc-lighting` relies on `BlockDef::opacity`, `BlockDef::emission`, `BlockDef::face_occlusion`, `BlockDef::occludes_face(dir.face_mask())`, and `Registry::get(id)` being O(1) and immutable.

## 9. Versioning

- **Breaking changes:** Reordering or removing any `builtin::*` ID, changing `BlockStateId::AIR` from `0`, changing `face_mask` bit positions, changing `is_motion_blocking` / `is_light_blocking` semantics, adding required fields to `BlockDef`, or adding variants to non-`#[non_exhaustive]` enums (`RegistryError`, `RenderLayer`, `BlockShape`, `ToolTag`).
- **On-disk/wire formats:** None defined by `zc-registry`. Persistence crates (`zc-save`, `zc-replay`) must serialize string keys (`BlockDef::key`) in a palette header rather than assuming `BlockStateId` numeric stability across engine versions.

## R1 integration clarifications: builtin light properties

Added after `zc-lighting` was built from this guide alone. Exact
`opacity` / `emission` / `face_occlusion` for every builtin state:

- Opaque cubes (`opacity 15, emission 0, face_occlusion ALL`): `zc:stone`,
  `zc:dirt`, `zc:grass_block`, `zc:sand`, `zc:gravel`, `zc:bedrock`,
  `zc:cobblestone`, `zc:oak_log`, `zc:oak_planks`, `zc:coal_ore`,
  `zc:iron_ore`, `zc:gold_ore`, `zc:diamond_ore`, `zc:redstone_lamp`.
- Full-cube emitters (`opacity 15, emission 15, face_occlusion ALL`):
  `zc:glowstone`, `zc:redstone_lamp_lit`. Lighting must let a block's own
  emission radiate from its surface despite `ALL` face occlusion; see the
  `zc-lighting` guide transfer rule.
- `zc:air`: `0 / 0 / NONE`. `zc:glass`: `0 / 0 / NONE`.
  `zc:oak_leaves`: `1 / 0 / NONE`. `zc:water`: `1 / 0 / NONE`.
  `zc:lava`: `15 / 15 / NONE`. `zc:torch`: `0 / 14 / NONE`.
  `zc:lantern`: `0 / 15 / NONE`.
  `zc:oak_slab_bottom`: `0 / 0 / NEG_Y`.
  `zc:oak_slab_top`: `0 / 0 / POS_Y`.

## R3 integration clarifications: builtin shapes and layers

Added after `zc-meshing` integration exposed two guide ambiguities:

- `BlockShape` by builtin: `zc:air`, `zc:water`, and `zc:lava` are
  `BlockShape::Empty`; `zc:torch` and `zc:lantern` are
  `BlockShape::NonFull`; `zc:oak_slab_bottom` is `SlabBottom` and
  `zc:oak_slab_top` is `SlabTop`; every other builtin is `FullCube`.
  **Fluid dispatch must check `render_layer == Fluid` before treating
  `Empty` as "nothing to mesh"** — water/lava are `Empty`-shaped but
  absolutely render.
- `RenderLayer` by builtin: `zc:oak_leaves`, `zc:torch`, and `zc:lantern`
  are `Cutout`; `zc:glass` is `Translucent`; `zc:water` and `zc:lava`
  are `Fluid`; `zc:air` is `Opaque` by convention (never meshed); every
  other builtin is `Opaque`. Torch/lantern geometry therefore lands in
  the mesher's cutout layer, not opaque.
- `BlockDef::is_full_cube()` checks `shape == FullCube` only; it does not
  imply face occlusion. Lighting/meshing occlusion decisions must use
  `occludes_face` / `face_occlusion` directly.
