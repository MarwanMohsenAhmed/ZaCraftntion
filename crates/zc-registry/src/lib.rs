//! Immutable block state definitions and properties for `ZaCraftntion`.
//!
//! `zc-registry` defines [`BlockStateId`], [`BlockDef`], [`RenderLayer`], [`BlockShape`],
//! [`ToolTag`], [`face_mask`], and the build-once, read-many [`Registry`].
//!
//! # Guarantees
//! - `BlockStateId::AIR` (`0`) is always pre-registered at index `0` with key `"zc:air"`.
//! - Every additional registered block receives a sequential `BlockStateId` starting at `1`.
//! - Once built, a [`Registry`] is immutable, so IDs remain stable for the lifetime of a session.
//! - Zero external dependencies (`std` only) and `#![forbid(unsafe_code)]`.
//!
//! # Example
//! ```
//! use zc_registry::{
//!     builtin, face_mask, BlockDef, BlockProps, BlockShape, Registry, RenderLayer, ToolTag,
//! };
//!
//! let reg = Registry::builtin();
//! assert_eq!(reg.len(), builtin::BUILTIN_COUNT);
//! assert_eq!(reg.get(builtin::TORCH).unwrap().emission, 14);
//!
//! let mut builder = Registry::builder();
//! let obsidian = builder
//!     .register(BlockDef {
//!         key: "zc:obsidian",
//!         opacity: 15,
//!         emission: 0,
//!         face_occlusion: face_mask::ALL,
//!         render_layer: RenderLayer::Opaque,
//!         shape: BlockShape::FullCube,
//!         has_collision: true,
//!         hardness: 50.0,
//!         tool: ToolTag::Pickaxe,
//!         props: BlockProps::DEFAULT,
//!     })
//!     .unwrap();
//! let custom = builder.build();
//! assert_eq!(custom.id_by_key("zc:obsidian"), Some(obsidian));
//! ```

#![forbid(unsafe_code)]

pub mod builtin;
pub mod shapes;
mod wave2_states;
mod wave3_states;
mod wave4_states;
mod wave5_states;
mod wave6_states;

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::iter::FusedIterator;

/// Maximum valid light opacity or emission level (`0..=15`).
pub const MAX_LIGHT_LEVEL: u8 = 15;

/// Six-bit face light occlusion masks matching the six cardinal axes.
///
/// Bit assignment matches `zc_world::Direction`:
/// - bit 0: `+Y` (Up)
/// - bit 1: `-Y` (Down)
/// - bit 2: `+Z` (South)
/// - bit 3: `-Z` (North)
/// - bit 4: `+X` (East)
/// - bit 5: `-X` (West)
pub mod face_mask {
    /// No faces occlude light.
    pub const NONE: u8 = 0;
    /// Top face (`+Y` / Up).
    pub const POS_Y: u8 = 1 << 0;
    /// Bottom face (`-Y` / Down).
    pub const NEG_Y: u8 = 1 << 1;
    /// South face (`+Z` / South).
    pub const POS_Z: u8 = 1 << 2;
    /// North face (`-Z` / North).
    pub const NEG_Z: u8 = 1 << 3;
    /// East face (`+X` / East).
    pub const POS_X: u8 = 1 << 4;
    /// West face (`-X` / West).
    pub const NEG_X: u8 = 1 << 5;
    /// All six faces occlude light (`0b0011_1111`).
    pub const ALL: u8 = POS_Y | NEG_Y | POS_Z | NEG_Z | POS_X | NEG_X;
}

/// Compact `u16` identifier for a registered block state.
///
/// `BlockStateId::AIR` (`0`) is reserved for air in every [`Registry`].
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockStateId(u16);

impl BlockStateId {
    /// Reserved ID for air (`0`).
    pub const AIR: Self = Self(0);

    /// Wraps a raw `u16` into a [`BlockStateId`].
    #[must_use]
    pub const fn new(raw: u16) -> Self {
        Self(raw)
    }

    /// Returns the underlying `u16` value.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }

    /// Returns `true` if this ID is [`BlockStateId::AIR`] (`0`).
    #[must_use]
    pub const fn is_air(self) -> bool {
        self.0 == 0
    }
}

impl fmt::Display for BlockStateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BlockStateId({})", self.0)
    }
}

/// Rendering pass classification for a block state.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RenderLayer {
    /// Fully opaque geometry rendered with backface culling and depth write.
    Opaque,
    /// Alpha-tested geometry (e.g. leaves, torches) rendered without blending.
    Cutout,
    /// Alpha-blended geometry (e.g. glass) requiring back-to-front sorting.
    Translucent,
    /// Fluid geometry (e.g. water, lava) with dedicated surface and flow handling.
    Fluid,
}

/// Minimal geometric shape classification used by meshing, lighting, and physics.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BlockShape {
    /// No solid geometry (air, fluids).
    Empty,
    /// Complete 1×1×1 unit cube.
    FullCube,
    /// Lower half-block (`y` in `[0.0, 0.5]`).
    SlabBottom,
    /// Upper half-block (`y` in `[0.5, 1.0]`).
    SlabTop,
    /// Non-full custom shape (e.g. torch, lantern).
    NonFull,
    /// Crossed diagonal quads (saplings, flowers, crops). No collision.
    Cross,
}

/// Preferred harvesting tool category for a block.
///
/// Represented as a 1-byte `Copy` enum rather than `&'static str` so downstream
/// gameplay code can match exhaustively with zero string comparisons.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ToolTag {
    /// No preferred tool (or unbreakable / hand-harvestable).
    None,
    /// Pickaxe (stone, ores, metal/masonry blocks).
    Pickaxe,
    /// Shovel (dirt, sand, gravel).
    Shovel,
    /// Axe (logs, planks, wooden slabs).
    Axe,
    /// Hoe (leaves, foliage).
    Hoe,
    /// Shears (leaves, wool-like blocks).
    Shears,
}

/// Minimum tool tier that harvests a block's drop (Minecraft tool levels).
/// Gold tools mine at high speed but harvest at [`ToolTier::Wood`] level.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ToolTier {
    /// Hand / any tool harvests.
    None,
    /// Wooden (and golden) tools.
    Wood,
    /// Stone (and copper) tools.
    Stone,
    /// Iron tools.
    Iron,
    /// Diamond tools.
    Diamond,
    /// Netherite tools.
    Netherite,
}

/// How a piston treats this block (Minecraft push reaction).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum PushReaction {
    /// Pushed and pulled normally, counts toward the 12-block limit.
    Normal,
    /// Destroyed (drops) when pushed into; never pulled.
    Destroy,
    /// Immovable: pistons cannot push or pull it (bedrock, obsidian).
    Block,
    /// Pushed but never pulled (glazed terracotta family).
    PushOnly,
}

/// Sound group for break/place/step (Minecraft sound type, subset).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SoundGroup {
    /// Stone-like.
    Stone,
    /// Wood-like.
    Wood,
    /// Gravel-like.
    Gravel,
    /// Grass-like.
    Grass,
    /// Sand-like.
    Sand,
    /// Glass-like.
    Glass,
    /// Metal-like.
    Metal,
    /// Soft foliage.
    Leaves,
    /// Bamboo wood (bamboo planks/mosaic - distinct Minecraft sound type).
    BambooWood,
    /// Deepslate (deepslate + deepslate ores - distinct sound type).
    Deepslate,
    /// Cherry wood (cherry log/planks - distinct sound type).
    CherryWood,
    /// Mangrove roots sound type.
    MangroveRoots,
    /// Muddy mangrove roots sound type.
    MuddyMangroveRoots,
    /// Mud sound type.
    Mud,
    /// Cherry leaves dedicated sound type.
    CherryLeaves,
    /// Azalea leaves dedicated sound type.
    AzaleaLeaves,
    /// Sponge sound type.
    Sponge,
    /// Wet sponge sound type (distinct hit volume).
    WetSponge,
    /// Wool sound type.
    Wool,
    /// Cobweb sound type.
    Cobweb,
    /// Iron block dedicated sound type.
    Iron,
    /// Snow sound type.
    Snow,
    /// Froglight sound type.
    Froglight,
    /// No sound (air, fluids).
    None,
}

/// Phase-0 gameplay properties (docs/blocks/PHASE0-FOUNDATION.md).
/// Every field is Minecraft data, not a heuristic: blast resistance is
/// NOT derived from hardness (stone 1.5/6.0, obsidian 50/1200), push
/// reaction is NOT derived from hardness (leaves destroy, obsidian blocks).
#[derive(Copy, Clone, Debug, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // flat Minecraft property row, flags are independent data
pub struct BlockProps {
    /// Explosion resistance (Minecraft `resistance`).
    pub blast_resistance: f32,
    /// Ground friction (0.6 default; ice 0.98, slime 0.8).
    pub friction: f32,
    /// Piston push reaction.
    pub push: PushReaction,
    /// Fire ignite odds (0 = never catches).
    pub ignite_odds: u8,
    /// Fire burn odds once burning.
    pub burn_odds: u8,
    /// Receives random ticks (grass spread, leaves decay, crops).
    pub random_tick: bool,
    /// Falls under gravity (sand, gravel, concrete powder, anvil).
    pub gravity: bool,
    /// Placement replaces this block (air, fluids, wire, tall grass).
    pub replaceable: bool,
    /// Map colour id (Minecraft map color palette index; 0 = none).
    pub map_color: u8,
    /// Sound group.
    pub sound: SoundGroup,
    /// Minimum tool tier to harvest the drop.
    pub tool_tier: ToolTier,
    /// True when the correct tool is required for any drop (stone/ores);
    /// false when the tool only changes speed (dirt, planks).
    pub requires_correct_tool: bool,
    /// Item key dropped by normal mining, if any. Probabilistic loot
    /// (gravel flint, leaves) is layered by the items engine on top.
    pub drop: Option<&'static str>,
    /// Mobs may spawn standing on this block (false for glass/leaves/fluids).
    pub spawn_surface: bool,
    /// Opaque to mob line-of-sight even when light passes (glass).
    pub sight_opaque: bool,
}

impl BlockProps {
    /// Neutral defaults: blast 0, friction 0.6, normal push, no fire,
    /// no random tick/gravity, not replaceable, no drop. Builtin rows
    /// override with Minecraft values in `builtin::apply_minecraft_props`.
    pub const DEFAULT: Self = Self {
        blast_resistance: 0.0,
        friction: 0.6,
        push: PushReaction::Normal,
        ignite_odds: 0,
        burn_odds: 0,
        random_tick: false,
        gravity: false,
        replaceable: false,
        map_color: 0,
        sound: SoundGroup::Stone,
        tool_tier: ToolTier::None,
        requires_correct_tool: false,
        drop: None,
        spawn_surface: true,
        sight_opaque: false,
    };
}

/// Static definition of a single block state's physical, lighting, and rendering properties.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BlockDef {
    /// Unique namespaced identifier (e.g. `"zc:stone"`).
    pub key: &'static str,
    /// Light attenuation through this block (`0..=15`; `0` = transparent, `15` = fully opaque).
    pub opacity: u8,
    /// Block light emitted by this block (`0..=15`).
    pub emission: u8,
    /// Six-bit per-face light occlusion mask (see [`face_mask`]).
    pub face_occlusion: u8,
    /// Rendering pass for this block.
    pub render_layer: RenderLayer,
    /// Geometric shape category.
    pub shape: BlockShape,
    /// Whether entities collide with this block.
    pub has_collision: bool,
    /// Mining hardness (`>= 0.0`, or `-1.0` for unbreakable blocks such as bedrock and air).
    pub hardness: f32,
    /// Preferred harvesting tool category.
    pub tool: ToolTag,
    /// Phase-0 gameplay properties (blast, push, fire, drops, ...).
    pub props: BlockProps,
}

impl BlockDef {
    /// Returns `true` if the block occupies a full 1×1×1 cube.
    #[must_use]
    pub const fn is_full_cube(&self) -> bool {
        matches!(self.shape, BlockShape::FullCube)
    }

    /// Returns `true` if the block can be mined/broken (`hardness >= 0.0`).
    #[must_use]
    pub const fn is_breakable(&self) -> bool {
        self.hardness >= 0.0
    }

    /// Returns `true` if this block counts toward the motion-blocking heightmap.
    ///
    /// Matches Minecraft's `MOTION_BLOCKING` semantics: blocks with collision or fluids.
    #[must_use]
    pub const fn is_motion_blocking(&self) -> bool {
        self.has_collision || matches!(self.render_layer, RenderLayer::Fluid)
    }

    /// Returns `true` if this block affects sky/block light attenuation or face occlusion.
    #[must_use]
    pub const fn is_light_blocking(&self) -> bool {
        self.opacity > 0 || self.face_occlusion != 0
    }

    /// Returns `true` if all bits in `mask` are set in `self.face_occlusion`.
    #[must_use]
    pub const fn occludes_face(&self, mask: u8) -> bool {
        (self.face_occlusion & mask) == mask && mask != 0
    }
}

/// Typed errors returned when registering block definitions into a [`RegistryBuilder`].
#[derive(Clone, Debug, PartialEq)]
pub enum RegistryError {
    /// A block definition had an empty `key`.
    EmptyKey,
    /// A block definition had a malformed `key` (must match `<namespace>:<name>` using
    /// lowercase ASCII `[a-z0-9_.-]` for namespace and `[a-z0-9_./-]` for name).
    InvalidKey(&'static str),
    /// A block definition reused a `key` that is already registered.
    DuplicateKey(&'static str),
    /// `opacity` exceeded [`MAX_LIGHT_LEVEL`] (`15`).
    OpacityOutOfRange {
        /// Key of the rejected block.
        key: &'static str,
        /// Invalid opacity value.
        value: u8,
    },
    /// `emission` exceeded [`MAX_LIGHT_LEVEL`] (`15`).
    EmissionOutOfRange {
        /// Key of the rejected block.
        key: &'static str,
        /// Invalid emission value.
        value: u8,
    },
    /// `face_occlusion` contained bits outside the 6-bit mask [`face_mask::ALL`].
    InvalidFaceOcclusion {
        /// Key of the rejected block.
        key: &'static str,
        /// Invalid bitmask value.
        mask: u8,
    },
    /// `hardness` was `NaN`, infinite, or negative other than `-1.0`.
    InvalidHardness {
        /// Key of the rejected block.
        key: &'static str,
        /// Invalid hardness value.
        value: f32,
    },
    /// Registration would exceed the `65_536` (`0..=u16::MAX`) maximum block state count.
    CapacityExceeded,
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => write!(f, "block key must not be empty"),
            Self::InvalidKey(key) => write!(
                f,
                "invalid block key {key:?} (must match <namespace>:<name> with lowercase ASCII [a-z0-9_.-] and [a-z0-9_./-])"
            ),
            Self::DuplicateKey(key) => write!(f, "duplicate block key: {key:?}"),
            Self::OpacityOutOfRange { key, value } => {
                write!(
                    f,
                    "block {key:?} opacity {value} exceeds maximum {MAX_LIGHT_LEVEL}"
                )
            }
            Self::EmissionOutOfRange { key, value } => {
                write!(
                    f,
                    "block {key:?} emission {value} exceeds maximum {MAX_LIGHT_LEVEL}"
                )
            }
            Self::InvalidFaceOcclusion { key, mask } => {
                write!(
                    f,
                    "block {key:?} face_occlusion 0x{mask:02x} has bits outside 0x{:02x}",
                    face_mask::ALL
                )
            }
            Self::InvalidHardness { key, value } => {
                write!(
                    f,
                    "block {key:?} has invalid hardness {value} (must be >= 0.0 or -1.0)"
                )
            }
            Self::CapacityExceeded => {
                write!(
                    f,
                    "registry capacity exceeded (maximum {} states)",
                    u32::from(u16::MAX) + 1
                )
            }
        }
    }
}

impl Error for RegistryError {}

fn is_valid_key(key: &str) -> bool {
    let Some((namespace, name)) = key.split_once(':') else {
        return false;
    };
    if namespace.is_empty() || name.is_empty() {
        return false;
    }
    let ns_ok = namespace
        .bytes()
        .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.'));
    let name_ok = name
        .bytes()
        .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.' | b'/'));
    ns_ok && name_ok
}

/// Mutable builder used to construct an immutable [`Registry`].
///
/// Air (`"zc:air"`, [`BlockStateId::AIR`]) is always pre-registered at index `0`.
#[derive(Clone, Debug)]
pub struct RegistryBuilder {
    defs: Vec<BlockDef>,
    by_key: HashMap<&'static str, BlockStateId>,
}

impl RegistryBuilder {
    /// Creates a new builder with [`BlockStateId::AIR`] (`"zc:air"`) pre-registered at ID `0`.
    #[must_use]
    pub fn new() -> Self {
        Self::with_capacity(1)
    }

    pub(crate) fn with_capacity(capacity: usize) -> Self {
        let cap = capacity.max(1);
        let air = BlockDef {
            key: "zc:air",
            opacity: 0,
            emission: 0,
            face_occlusion: face_mask::NONE,
            render_layer: RenderLayer::Opaque,
            shape: BlockShape::Empty,
            has_collision: false,
            hardness: -1.0,
            tool: ToolTag::None,
            props: BlockProps {
                replaceable: true,
                spawn_surface: false,
                sight_opaque: false,
                sound: SoundGroup::None,
                drop: None,
                ..BlockProps::DEFAULT
            },
        };
        let mut defs = Vec::with_capacity(cap);
        defs.push(air);
        let mut by_key = HashMap::with_capacity(cap);
        by_key.insert(air.key, BlockStateId::AIR);
        Self { defs, by_key }
    }

    /// Validates and registers a [`BlockDef`], returning its assigned sequential [`BlockStateId`].
    ///
    /// Negative zero (`-0.0`) hardness is canonicalized to `0.0`.
    ///
    /// # Errors
    /// Returns a [`RegistryError`] if the key is empty, malformed, or duplicated, `opacity` or
    /// `emission` exceeds `15`, `face_occlusion` has bits outside [`face_mask::ALL`], `hardness`
    /// is invalid, or the `65_536` (`0..=u16::MAX`) capacity is reached. On error, the builder
    /// state is unchanged.
    pub fn register(&mut self, mut def: BlockDef) -> Result<BlockStateId, RegistryError> {
        if def.key.is_empty() {
            return Err(RegistryError::EmptyKey);
        }
        if !is_valid_key(def.key) {
            return Err(RegistryError::InvalidKey(def.key));
        }
        if self.by_key.contains_key(def.key) {
            return Err(RegistryError::DuplicateKey(def.key));
        }
        if def.opacity > MAX_LIGHT_LEVEL {
            return Err(RegistryError::OpacityOutOfRange {
                key: def.key,
                value: def.opacity,
            });
        }
        if def.emission > MAX_LIGHT_LEVEL {
            return Err(RegistryError::EmissionOutOfRange {
                key: def.key,
                value: def.emission,
            });
        }
        if (def.face_occlusion & !face_mask::ALL) != 0 {
            return Err(RegistryError::InvalidFaceOcclusion {
                key: def.key,
                mask: def.face_occlusion,
            });
        }
        let valid_hardness = def.hardness.is_finite()
            && (def.hardness >= 0.0 || def.hardness.to_bits() == (-1.0_f32).to_bits());
        if !valid_hardness {
            return Err(RegistryError::InvalidHardness {
                key: def.key,
                value: def.hardness,
            });
        }
        if def.hardness.to_bits() == (-0.0_f32).to_bits() {
            def.hardness = 0.0;
        }
        let raw_id = u16::try_from(self.defs.len()).map_err(|_| RegistryError::CapacityExceeded)?;

        let id = BlockStateId::new(raw_id);
        self.defs.push(def);
        self.by_key.insert(def.key, id);
        Ok(id)
    }

    /// Returns the number of currently registered block states (including air).
    #[must_use]
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    /// Returns `true` if no block states are registered (always `false` since air is pre-registered).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// Freezes the builder into an immutable [`Registry`].
    #[must_use]
    pub fn build(mut self) -> Registry {
        self.by_key.shrink_to_fit();
        Registry {
            defs: self.defs.into_boxed_slice(),
            by_key: self.by_key,
        }
    }
}

impl Default for RegistryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Immutable, frozen block state registry.
///
/// Lookup by [`BlockStateId`] is an O(1) slice index; lookup by string key is O(1) expected time.
/// Iteration via [`Registry::iter`] is deterministic in ascending [`BlockStateId`] order.
#[derive(Clone, Debug)]
pub struct Registry {
    defs: Box<[BlockDef]>,
    by_key: HashMap<&'static str, BlockStateId>,
}

impl Registry {
    /// Starts a new [`RegistryBuilder`] with air pre-registered at ID `0`.
    #[must_use]
    pub fn builder() -> RegistryBuilder {
        RegistryBuilder::new()
    }

    /// Constructs the built-in seed registry containing the builtin block states
    /// (air + appended waves; see [`builtin::BUILTIN_COUNT`]).
    #[must_use]
    pub fn builtin() -> Self {
        builtin::build_builtin_registry()
    }

    /// Looks up a [`BlockDef`] by [`BlockStateId`] in O(1) time.
    #[must_use]
    pub fn get(&self, id: BlockStateId) -> Option<&BlockDef> {
        self.defs.get(usize::from(id.get()))
    }

    /// Returns `true` if `id` is registered in this registry.
    #[must_use]
    pub fn contains_id(&self, id: BlockStateId) -> bool {
        usize::from(id.get()) < self.defs.len()
    }

    /// Looks up a [`BlockStateId`] by namespaced key in O(1) expected time.
    #[must_use]
    pub fn id_by_key(&self, key: &str) -> Option<BlockStateId> {
        self.by_key.get(key).copied()
    }

    /// Looks up both [`BlockStateId`] and [`BlockDef`] by namespaced key.
    #[must_use]
    pub fn get_by_key(&self, key: &str) -> Option<(BlockStateId, &BlockDef)> {
        let id = self.id_by_key(key)?;
        let def = self.get(id)?;
        Some((id, def))
    }

    /// Returns the total number of registered block states (always `>= 1` because of air).
    #[must_use]
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    /// Returns `true` if the registry contains no block states (always `false`).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// Iterates over all registered `(BlockStateId, &BlockDef)` pairs in ascending ID order.
    pub fn iter(
        &self,
    ) -> impl ExactSizeIterator<Item = (BlockStateId, &BlockDef)> + DoubleEndedIterator + FusedIterator
    {
        self.defs.iter().enumerate().map(|(idx, def)| {
            // `RegistryBuilder::register` bounds `defs.len() <= 65_536`, so `idx <= u16::MAX`.
            let raw = u16::try_from(idx).unwrap_or(u16::MAX);
            (BlockStateId::new(raw), def)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::mem::size_of;

    fn sample_def(key: &'static str) -> BlockDef {
        BlockDef {
            key,
            opacity: 15,
            emission: 0,
            face_occlusion: face_mask::ALL,
            render_layer: RenderLayer::Opaque,
            shape: BlockShape::FullCube,
            has_collision: true,
            hardness: 1.5,
            tool: ToolTag::Pickaxe,
            props: BlockProps::DEFAULT,
        }
    }

    #[test]
    fn opaque_cubes_have_props_arm() {
        // Guard: region-edit scripts deleted wave-23 arms silently;
        // an opaque cube on DEFAULT props (blast 0) fails loudly.
        let reg = Registry::builtin();
        for raw in 1..reg.len() {
            let id = BlockStateId::new(u16::try_from(raw).unwrap());
            let def = reg.get(id).expect("builtin def");
            if def.opacity >= 15 && def.hardness > 0.0 {
                assert!(
                    def.props.blast_resistance > 0.0,
                    "{} has default props (missing arm?)",
                    def.key
                );
            }
        }
    }

    #[test]
    fn air_is_pre_registered_at_zero() {
        let reg = Registry::builder().build();
        assert_eq!(reg.len(), 1);
        assert!(!reg.is_empty());
        assert_eq!(BlockStateId::AIR.get(), 0);
        assert!(BlockStateId::AIR.is_air());
        assert_eq!(reg.id_by_key("zc:air"), Some(BlockStateId::AIR));
        let air = reg.get(BlockStateId::AIR).expect("air must exist");
        assert_eq!(air.key, "zc:air");
        assert_eq!(air.opacity, 0);
        assert_eq!(air.emission, 0);
        assert_eq!(air.face_occlusion, face_mask::NONE);
        assert_eq!(air.render_layer, RenderLayer::Opaque);
        assert_eq!(air.shape, BlockShape::Empty);
        assert!(!air.has_collision);
        assert!(!air.is_breakable());
        assert!(!air.is_full_cube());
        assert!(!air.is_motion_blocking());
        assert!(!air.is_light_blocking());
        assert_eq!(air.tool, ToolTag::None);
    }

    #[test]
    fn sequential_ids_and_lookup_agreement() {
        let mut builder = Registry::builder();
        let id1 = builder.register(sample_def("zc:alpha")).unwrap();
        let id2 = builder.register(sample_def("zc:beta")).unwrap();
        let id3 = builder.register(sample_def("zc:gamma")).unwrap();

        assert_eq!(id1, BlockStateId::new(1));
        assert_eq!(id2, BlockStateId::new(2));
        assert_eq!(id3, BlockStateId::new(3));

        let reg = builder.build();
        assert_eq!(reg.len(), 4);

        for (id, def) in reg.iter() {
            assert_eq!(reg.id_by_key(def.key), Some(id));
            assert_eq!(reg.get(id), Some(def));
            assert_eq!(reg.get_by_key(def.key), Some((id, def)));
        }
    }

    #[test]
    fn rejects_duplicate_key_and_preserves_state() {
        let mut builder = Registry::builder();
        assert_eq!(
            builder.register(sample_def("zc:air")),
            Err(RegistryError::DuplicateKey("zc:air"))
        );
        let stone = builder.register(sample_def("zc:stone")).unwrap();
        assert_eq!(stone, BlockStateId::new(1));
        assert_eq!(
            builder.register(sample_def("zc:stone")),
            Err(RegistryError::DuplicateKey("zc:stone"))
        );
        assert_eq!(builder.len(), 2);
    }

    #[test]
    fn rejects_invalid_properties() {
        let mut builder = Registry::builder();

        let empty = BlockDef {
            key: "",
            ..sample_def("zc:x")
        };
        assert_eq!(builder.register(empty), Err(RegistryError::EmptyKey));

        let bad_opacity = BlockDef {
            opacity: 16,
            ..sample_def("zc:bad_opacity")
        };
        assert_eq!(
            builder.register(bad_opacity),
            Err(RegistryError::OpacityOutOfRange {
                key: "zc:bad_opacity",
                value: 16,
            })
        );

        let bad_emission = BlockDef {
            emission: 16,
            ..sample_def("zc:bad_emission")
        };
        assert_eq!(
            builder.register(bad_emission),
            Err(RegistryError::EmissionOutOfRange {
                key: "zc:bad_emission",
                value: 16,
            })
        );

        let bad_mask = BlockDef {
            face_occlusion: 0b0100_0000,
            ..sample_def("zc:bad_mask")
        };
        assert_eq!(
            builder.register(bad_mask),
            Err(RegistryError::InvalidFaceOcclusion {
                key: "zc:bad_mask",
                mask: 0b0100_0000,
            })
        );

        let bad_hardness_neg = BlockDef {
            hardness: -2.0,
            ..sample_def("zc:bad_hardness_neg")
        };
        assert_eq!(
            builder.register(bad_hardness_neg),
            Err(RegistryError::InvalidHardness {
                key: "zc:bad_hardness_neg",
                value: -2.0,
            })
        );

        let bad_hardness_nan = BlockDef {
            hardness: f32::NAN,
            ..sample_def("zc:bad_hardness_nan")
        };
        assert!(matches!(
            builder.register(bad_hardness_nan),
            Err(RegistryError::InvalidHardness {
                key: "zc:bad_hardness_nan",
                ..
            })
        ));

        assert_eq!(builder.len(), 1);
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one contract test over the whole builtin palette
    fn builtin_covers_property_space_and_matches_constants() {
        let reg = Registry::builtin();
        assert_eq!(reg.len(), builtin::BUILTIN_COUNT);

        // Verify constant IDs align with keys.
        let checks = [
            (builtin::AIR, "zc:air"),
            (builtin::STONE, "zc:stone"),
            (builtin::DIRT, "zc:dirt"),
            (builtin::GRASS_BLOCK, "zc:grass_block"),
            (builtin::GRASS_BLOCK_SNOWY, "zc:grass_block_snowy"),
            (builtin::SAND, "zc:sand"),
            (builtin::GRAVEL, "zc:gravel"),
            (builtin::BEDROCK, "zc:bedrock"),
            (builtin::COBBLESTONE, "zc:cobblestone"),
            (builtin::OAK_LOG, "zc:oak_log"),
            (builtin::OAK_LEAVES, "zc:oak_leaves"),
            (builtin::OAK_PLANKS, "zc:oak_planks"),
            (builtin::GLASS, "zc:glass"),
            (builtin::WATER, "zc:water"),
            (builtin::LAVA, "zc:lava"),
            (builtin::COAL_ORE, "zc:coal_ore"),
            (builtin::IRON_ORE, "zc:iron_ore"),
            (builtin::GOLD_ORE, "zc:gold_ore"),
            (builtin::DIAMOND_ORE, "zc:diamond_ore"),
            (builtin::TORCH, "zc:torch"),
            (builtin::LANTERN, "zc:lantern"),
            (builtin::GLOWSTONE, "zc:glowstone"),
            (builtin::OAK_SLAB_BOTTOM, "zc:oak_slab_bottom"),
            (builtin::OAK_SLAB_TOP, "zc:oak_slab_top"),
            (builtin::REDSTONE_LAMP, "zc:redstone_lamp"),
            (builtin::REDSTONE_LAMP_LIT, "zc:redstone_lamp_lit"),
            (builtin::WATER_LEVEL_7, "zc:water_level_7"),
            (builtin::WATER_LEVEL_6, "zc:water_level_6"),
            (builtin::WATER_LEVEL_5, "zc:water_level_5"),
            (builtin::WATER_LEVEL_4, "zc:water_level_4"),
            (builtin::WATER_LEVEL_3, "zc:water_level_3"),
            (builtin::WATER_LEVEL_2, "zc:water_level_2"),
            (builtin::WATER_LEVEL_1, "zc:water_level_1"),
            (builtin::LAVA_LEVEL_3, "zc:lava_level_3"),
            (builtin::LAVA_LEVEL_2, "zc:lava_level_2"),
            (builtin::LAVA_LEVEL_1, "zc:lava_level_1"),
            (builtin::OBSIDIAN, "zc:obsidian"),
            (
                builtin::redstone_wire_state(0).unwrap(),
                "zc:redstone_wire_0",
            ),
            (
                builtin::redstone_wire_state(1).unwrap(),
                "zc:redstone_wire_1",
            ),
            (
                builtin::redstone_wire_state(2).unwrap(),
                "zc:redstone_wire_2",
            ),
            (
                builtin::redstone_wire_state(3).unwrap(),
                "zc:redstone_wire_3",
            ),
            (
                builtin::redstone_wire_state(4).unwrap(),
                "zc:redstone_wire_4",
            ),
            (
                builtin::redstone_wire_state(5).unwrap(),
                "zc:redstone_wire_5",
            ),
            (
                builtin::redstone_wire_state(6).unwrap(),
                "zc:redstone_wire_6",
            ),
            (
                builtin::redstone_wire_state(7).unwrap(),
                "zc:redstone_wire_7",
            ),
            (
                builtin::redstone_wire_state(8).unwrap(),
                "zc:redstone_wire_8",
            ),
            (
                builtin::redstone_wire_state(9).unwrap(),
                "zc:redstone_wire_9",
            ),
            (
                builtin::redstone_wire_state(10).unwrap(),
                "zc:redstone_wire_10",
            ),
            (
                builtin::redstone_wire_state(11).unwrap(),
                "zc:redstone_wire_11",
            ),
            (
                builtin::redstone_wire_state(12).unwrap(),
                "zc:redstone_wire_12",
            ),
            (
                builtin::redstone_wire_state(13).unwrap(),
                "zc:redstone_wire_13",
            ),
            (
                builtin::redstone_wire_state(14).unwrap(),
                "zc:redstone_wire_14",
            ),
            (
                builtin::redstone_wire_state(15).unwrap(),
                "zc:redstone_wire_15",
            ),
            (builtin::REDSTONE_TORCH, "zc:redstone_torch"),
            (builtin::REDSTONE_TORCH_OFF, "zc:redstone_torch_off"),
            (builtin::LEVER_OFF, "zc:lever_off"),
            (builtin::LEVER_ON, "zc:lever_on"),
            (builtin::TNT, "zc:tnt"),
            (builtin::TNT_PRIMED, "zc:tnt_primed"),
            (
                builtin::piston_state(false, false, 0).unwrap(),
                "zc:piston_up",
            ),
            (
                builtin::piston_state(false, false, 1).unwrap(),
                "zc:piston_down",
            ),
            (
                builtin::piston_state(false, false, 2).unwrap(),
                "zc:piston_south",
            ),
            (
                builtin::piston_state(false, false, 3).unwrap(),
                "zc:piston_north",
            ),
            (
                builtin::piston_state(false, false, 4).unwrap(),
                "zc:piston_east",
            ),
            (
                builtin::piston_state(false, false, 5).unwrap(),
                "zc:piston_west",
            ),
            (
                builtin::piston_state(false, true, 0).unwrap(),
                "zc:piston_extended_up",
            ),
            (
                builtin::piston_state(false, true, 1).unwrap(),
                "zc:piston_extended_down",
            ),
            (
                builtin::piston_state(false, true, 2).unwrap(),
                "zc:piston_extended_south",
            ),
            (
                builtin::piston_state(false, true, 3).unwrap(),
                "zc:piston_extended_north",
            ),
            (
                builtin::piston_state(false, true, 4).unwrap(),
                "zc:piston_extended_east",
            ),
            (
                builtin::piston_state(false, true, 5).unwrap(),
                "zc:piston_extended_west",
            ),
            (
                builtin::piston_state(true, false, 0).unwrap(),
                "zc:sticky_piston_up",
            ),
            (
                builtin::piston_state(true, false, 1).unwrap(),
                "zc:sticky_piston_down",
            ),
            (
                builtin::piston_state(true, false, 2).unwrap(),
                "zc:sticky_piston_south",
            ),
            (
                builtin::piston_state(true, false, 3).unwrap(),
                "zc:sticky_piston_north",
            ),
            (
                builtin::piston_state(true, false, 4).unwrap(),
                "zc:sticky_piston_east",
            ),
            (
                builtin::piston_state(true, false, 5).unwrap(),
                "zc:sticky_piston_west",
            ),
            (
                builtin::piston_state(true, true, 0).unwrap(),
                "zc:sticky_piston_extended_up",
            ),
            (
                builtin::piston_state(true, true, 1).unwrap(),
                "zc:sticky_piston_extended_down",
            ),
            (
                builtin::piston_state(true, true, 2).unwrap(),
                "zc:sticky_piston_extended_south",
            ),
            (
                builtin::piston_state(true, true, 3).unwrap(),
                "zc:sticky_piston_extended_north",
            ),
            (
                builtin::piston_state(true, true, 4).unwrap(),
                "zc:sticky_piston_extended_east",
            ),
            (
                builtin::piston_state(true, true, 5).unwrap(),
                "zc:sticky_piston_extended_west",
            ),
            (builtin::piston_head_state(0).unwrap(), "zc:piston_head_up"),
            (
                builtin::piston_head_state(1).unwrap(),
                "zc:piston_head_down",
            ),
            (
                builtin::piston_head_state(2).unwrap(),
                "zc:piston_head_south",
            ),
            (
                builtin::piston_head_state(3).unwrap(),
                "zc:piston_head_north",
            ),
            (
                builtin::piston_head_state(4).unwrap(),
                "zc:piston_head_east",
            ),
            (
                builtin::piston_head_state(5).unwrap(),
                "zc:piston_head_west",
            ),
        ];
        assert_eq!(
            checks.len() + 36 + (builtin::BUILTIN_COUNT - 125),
            builtin::BUILTIN_COUNT
        ); // +command +appended waves
           // Command blocks: kind x powered x facing, keys follow the layout.
        let facings = ["up", "down", "south", "north", "east", "west"];
        let bases = [
            "command_block",
            "chain_command_block",
            "repeating_command_block",
        ];
        for (kind, base) in bases.iter().enumerate() {
            for powered in [false, true] {
                for (facing, fname) in facings.iter().enumerate() {
                    let id = builtin::command_block_state(
                        u8::try_from(kind).unwrap(),
                        powered,
                        u8::try_from(facing).unwrap(),
                    )
                    .unwrap();
                    let suffix = if powered { "_powered" } else { "" };
                    let key = format!("zc:{base}_{fname}{suffix}");
                    assert_eq!(reg.id_by_key(&key), Some(id), "mismatch for {key}");
                    assert_eq!(
                        builtin::command_block_kind(id),
                        Some(u8::try_from(kind).unwrap())
                    );
                    assert_eq!(builtin::command_block_powered(id), powered);
                    assert_eq!(
                        builtin::command_block_facing(id),
                        Some(u8::try_from(facing).unwrap())
                    );
                    assert_eq!(reg.get(id).unwrap().hardness, -1.0);
                }
            }
        }
        for (id, key) in checks {
            assert_eq!(reg.id_by_key(key), Some(id), "mismatch for {key}");
            assert_eq!(reg.get(id).map(|d| d.key), Some(key));
        }

        // Emission checks
        assert_eq!(reg.get(builtin::TORCH).unwrap().emission, 14);
        assert_eq!(reg.get(builtin::LANTERN).unwrap().emission, 15);
        assert_eq!(reg.get(builtin::GLOWSTONE).unwrap().emission, 15);
        assert_eq!(reg.get(builtin::LAVA).unwrap().emission, 15);
        assert_eq!(reg.get(builtin::REDSTONE_LAMP).unwrap().emission, 0);
        assert_eq!(reg.get(builtin::REDSTONE_LAMP_LIT).unwrap().emission, 15);

        // Transparency & fluid checks
        let glass = reg.get(builtin::GLASS).unwrap();
        assert_eq!(glass.opacity, 0);
        // Java clear glass is alpha-tested cutout, not blended translucent.
        assert_eq!(glass.render_layer, RenderLayer::Cutout);
        assert!(!glass.props.spawn_surface);
        assert!(glass.props.sight_opaque);

        // Phase-0 Minecraft property rows (wave-1 blocks).
        let stone = reg.get(builtin::STONE).unwrap();
        assert_eq!(stone.props.blast_resistance, 6.0);
        assert_eq!(stone.props.drop, Some("zc:cobblestone"));
        assert!(stone.props.requires_correct_tool);
        assert_eq!(stone.props.tool_tier, ToolTier::Wood);
        let grass = reg.get(builtin::GRASS_BLOCK).unwrap();
        assert!(grass.props.random_tick);
        assert_eq!(grass.props.drop, Some("zc:dirt"));
        assert!(reg.get(builtin::SAND).unwrap().props.gravity);
        assert!(reg.get(builtin::GRAVEL).unwrap().props.gravity);
        assert_eq!(
            reg.get(builtin::OBSIDIAN).unwrap().props.push,
            PushReaction::Block
        );
        assert_eq!(
            reg.get(builtin::OAK_LEAVES).unwrap().props.push,
            PushReaction::Destroy
        );
        assert_eq!(reg.get(builtin::LAVA).unwrap().opacity, 1);
        assert_eq!(reg.get(builtin::LEVER_OFF).unwrap().hardness, 0.5);
        assert_eq!(glass.face_occlusion, face_mask::NONE);

        let leaves = reg.get(builtin::OAK_LEAVES).unwrap();
        assert_eq!(leaves.opacity, 1);
        assert_eq!(leaves.render_layer, RenderLayer::Cutout);

        let water = reg.get(builtin::WATER).unwrap();
        assert_eq!(water.opacity, 1);
        assert_eq!(water.render_layer, RenderLayer::Fluid);
        assert!(!water.has_collision);
        assert!(water.is_motion_blocking());

        // Slab per-face occlusion checks
        let slab_bot = reg.get(builtin::OAK_SLAB_BOTTOM).unwrap();
        assert_eq!(slab_bot.shape, BlockShape::SlabBottom);
        assert!(slab_bot.occludes_face(face_mask::NEG_Y));
        assert!(!slab_bot.occludes_face(face_mask::POS_Y));

        let slab_top = reg.get(builtin::OAK_SLAB_TOP).unwrap();
        assert_eq!(slab_top.shape, BlockShape::SlabTop);
        assert!(slab_top.occludes_face(face_mask::POS_Y));
        assert!(!slab_top.occludes_face(face_mask::NEG_Y));

        // Bedrock unbreakable
        let bedrock = reg.get(builtin::BEDROCK).unwrap();
        assert!(!bedrock.is_breakable());

        // Fluid kind/level contract (R6a): source = 8, water 7..=1,
        // lava 3..=1, round-trip through fluid_state, non-fluids are None.
        assert_eq!(
            builtin::fluid_kind(builtin::WATER),
            Some(builtin::FluidKind::Water)
        );
        assert_eq!(
            builtin::fluid_kind(builtin::WATER_LEVEL_1),
            Some(builtin::FluidKind::Water)
        );
        assert_eq!(
            builtin::fluid_kind(builtin::LAVA_LEVEL_3),
            Some(builtin::FluidKind::Lava)
        );
        assert_eq!(builtin::fluid_kind(builtin::STONE), None);
        assert_eq!(builtin::fluid_level(builtin::WATER), Some(8));
        assert_eq!(builtin::fluid_level(builtin::LAVA), Some(8));
        assert_eq!(builtin::fluid_level(builtin::WATER_LEVEL_7), Some(7));
        assert_eq!(builtin::fluid_level(builtin::LAVA_LEVEL_1), Some(1));
        assert_eq!(builtin::fluid_level(builtin::AIR), None);
        for level in 1..=8_u8 {
            let id = builtin::fluid_state(builtin::FluidKind::Water, level).unwrap();
            assert_eq!(builtin::fluid_level(id), Some(level));
            assert_eq!(builtin::fluid_kind(id), Some(builtin::FluidKind::Water));
        }
        assert_eq!(
            builtin::fluid_state(builtin::FluidKind::Lava, 8),
            Some(builtin::LAVA)
        );
        assert_eq!(builtin::fluid_state(builtin::FluidKind::Lava, 7), None);
        assert_eq!(builtin::fluid_state(builtin::FluidKind::Water, 0), None);
        assert!(builtin::is_fluid_source(builtin::WATER));
        assert!(!builtin::is_fluid_source(builtin::WATER_LEVEL_7));
    }

    #[test]
    fn rejects_malformed_keys_and_accepts_valid_namespaced_keys() {
        let mut builder = Registry::builder();
        let bad_keys = [
            " ",
            "stone",
            ":stone",
            "zc:",
            ":",
            "zc:a:b",
            "ZC:stone",
            "zc:Stone",
            "zc:stone ",
            " zc:stone",
            "zc:stone\n",
            "zc/sub:stone",
            "zc:my block",
        ];
        for key in bad_keys {
            assert_eq!(
                builder.register(sample_def(key)),
                Err(RegistryError::InvalidKey(key)),
                "expected InvalidKey for {key:?}"
            );
        }
        assert_eq!(builder.len(), 1);

        let good_keys = ["zc:stone_bricks", "my-mod.v1:sub/path_01-a.b", "a:0"];
        for (i, key) in good_keys.iter().enumerate() {
            let id = builder.register(sample_def(key)).unwrap();
            assert_eq!(usize::from(id.get()), i + 1);
        }
        assert_eq!(builder.len(), 1 + good_keys.len());
    }

    #[test]
    fn hardness_edge_cases_and_negative_zero_canonicalization() {
        let mut builder = Registry::builder();

        for bad in [f32::INFINITY, f32::NEG_INFINITY, -0.0001, -0.9999, -1.0001] {
            assert_eq!(
                builder.register(BlockDef {
                    hardness: bad,
                    ..sample_def("zc:bad_h")
                }),
                Err(RegistryError::InvalidHardness {
                    key: "zc:bad_h",
                    value: bad,
                })
            );
        }

        let neg_zero_id = builder
            .register(BlockDef {
                hardness: -0.0,
                ..sample_def("zc:neg_zero")
            })
            .unwrap();
        let zero_id = builder
            .register(BlockDef {
                hardness: 0.0,
                ..sample_def("zc:zero")
            })
            .unwrap();
        let unbreakable_id = builder
            .register(BlockDef {
                hardness: -1.0,
                ..sample_def("zc:unbreakable")
            })
            .unwrap();

        let reg = builder.build();
        let neg_zero = reg.get(neg_zero_id).unwrap();
        assert_eq!(neg_zero.hardness.to_bits(), 0.0_f32.to_bits());
        assert!(neg_zero.is_breakable());
        assert!(reg.get(zero_id).unwrap().is_breakable());
        assert!(!reg.get(unbreakable_id).unwrap().is_breakable());
    }

    #[test]
    fn face_occlusion_validation_and_predicate_edge_cases() {
        let mut builder = Registry::builder();
        for bad_mask in [0b1000_0000, 0b1100_0000, 0b1111_1111, face_mask::ALL | 0x40] {
            assert_eq!(
                builder.register(BlockDef {
                    face_occlusion: bad_mask,
                    ..sample_def("zc:bad_face")
                }),
                Err(RegistryError::InvalidFaceOcclusion {
                    key: "zc:bad_face",
                    mask: bad_mask,
                })
            );
        }

        let reg = Registry::builtin();
        let stone = reg.get(builtin::STONE).unwrap();
        assert!(!stone.occludes_face(face_mask::NONE));
        assert!(stone.occludes_face(face_mask::ALL));
        assert!(stone.occludes_face(face_mask::POS_Y | face_mask::NEG_Y));
        assert!(!stone.occludes_face(0b0100_0000));
        assert!(!stone.occludes_face(face_mask::POS_Y | 0b1000_0000));

        let slab_bot = reg.get(builtin::OAK_SLAB_BOTTOM).unwrap();
        assert!(!slab_bot.occludes_face(face_mask::NONE));
        assert!(slab_bot.occludes_face(face_mask::NEG_Y));
        assert!(!slab_bot.occludes_face(face_mask::NEG_Y | face_mask::POS_Y));
    }

    #[test]
    fn predicates_across_block_categories() {
        let reg = Registry::builtin();

        let stone = reg.get(builtin::STONE).unwrap();
        assert!(stone.is_full_cube());
        assert!(stone.is_breakable());
        assert!(stone.is_motion_blocking());
        assert!(stone.is_light_blocking());

        let glass = reg.get(builtin::GLASS).unwrap();
        assert!(glass.is_full_cube());
        assert!(glass.is_breakable());
        assert!(glass.is_motion_blocking());
        assert!(!glass.is_light_blocking());

        let leaves = reg.get(builtin::OAK_LEAVES).unwrap();
        assert!(leaves.is_full_cube());
        assert!(leaves.is_light_blocking());

        let slab = reg.get(builtin::OAK_SLAB_BOTTOM).unwrap();
        assert!(!slab.is_full_cube());
        assert!(slab.is_motion_blocking());
        assert!(slab.is_light_blocking());

        let torch = reg.get(builtin::TORCH).unwrap();
        assert!(!torch.is_full_cube());
        assert!(torch.is_breakable());
        assert!(!torch.is_motion_blocking());
        assert!(!torch.is_light_blocking());

        let lava = reg.get(builtin::LAVA).unwrap();
        assert!(!lava.is_full_cube());
        assert!(!lava.has_collision);
        assert!(lava.is_motion_blocking());
        assert!(lava.is_light_blocking());
    }

    #[test]
    fn lookups_contains_id_builder_default_and_iter_bounds() {
        let builder = RegistryBuilder::default();
        assert!(!builder.is_empty());
        assert_eq!(builder.len(), 1);

        let reg = Registry::builtin();
        assert!(reg.contains_id(builtin::AIR));
        assert!(reg.contains_id(builtin::REDSTONE_LAMP_LIT));
        // Last builtin id is BUILTIN_COUNT-1; BUILTIN_COUNT is out of range.
        let last = u16::try_from(builtin::BUILTIN_COUNT - 1).unwrap();
        assert!(reg.contains_id(BlockStateId::new(last)));
        assert!(!reg.contains_id(BlockStateId::new(last + 1)));
        assert!(!reg.contains_id(BlockStateId::new(u16::MAX)));
        assert!(reg.get(BlockStateId::new(last + 1)).is_none());
        assert!(reg.id_by_key("zc:missing").is_none());
        assert!(reg.get_by_key("zc:missing").is_none());

        let iter = reg.iter();
        assert_eq!(iter.len(), builtin::BUILTIN_COUNT);
        let forward: Vec<BlockStateId> = reg.iter().map(|(id, _)| id).collect();
        let mut reverse: Vec<BlockStateId> = reg.iter().rev().map(|(id, _)| id).collect();
        reverse.reverse();
        assert_eq!(forward, reverse);
    }

    #[test]
    fn block_state_id_traits_and_error_display() {
        assert_eq!(BlockStateId::default(), BlockStateId::AIR);
        assert_eq!(format!("{}", BlockStateId::new(7)), "BlockStateId(7)");
        assert!(BlockStateId::AIR < BlockStateId::new(1));
        assert!(!BlockStateId::new(1).is_air());

        let mut set = HashSet::new();
        set.insert(BlockStateId::AIR);
        set.insert(BlockStateId::new(1));
        assert_eq!(set.len(), 2);

        let errors = [
            RegistryError::EmptyKey,
            RegistryError::InvalidKey("bad"),
            RegistryError::DuplicateKey("zc:stone"),
            RegistryError::OpacityOutOfRange {
                key: "zc:a",
                value: 16,
            },
            RegistryError::EmissionOutOfRange {
                key: "zc:a",
                value: 20,
            },
            RegistryError::InvalidFaceOcclusion {
                key: "zc:a",
                mask: 0x80,
            },
            RegistryError::InvalidHardness {
                key: "zc:a",
                value: -2.0,
            },
            RegistryError::CapacityExceeded,
        ];
        for err in errors {
            let msg = err.to_string();
            assert_ne!(msg, "");
            let _: &dyn Error = &err;
        }
        assert!(RegistryError::CapacityExceeded
            .to_string()
            .contains("65536"));
    }

    #[test]
    fn capacity_allows_all_65536_u16_ids_then_rejects() {
        // Test the exact u16 boundary (ID 65_535 accepted, 65_537th state rejected)
        // without allocating 65k static strings by pre-filling `defs` directly.
        let mut builder = RegistryBuilder::with_capacity(usize::from(u16::MAX) + 1);
        builder
            .defs
            .resize(usize::from(u16::MAX), sample_def("zc:pad"));
        assert_eq!(builder.len(), usize::from(u16::MAX));

        let last_id = builder.register(sample_def("zc:last_valid")).unwrap();
        assert_eq!(last_id, BlockStateId::new(u16::MAX));
        assert_eq!(builder.len(), usize::from(u16::MAX) + 1);

        assert_eq!(
            builder.register(sample_def("zc:overflow")),
            Err(RegistryError::CapacityExceeded)
        );
        assert_eq!(builder.len(), usize::from(u16::MAX) + 1);

        let reg = builder.build();
        assert!(reg.contains_id(BlockStateId::new(u16::MAX)));
        assert_eq!(
            reg.get(BlockStateId::new(u16::MAX)).map(|d| d.key),
            Some("zc:last_valid")
        );
        assert_eq!(
            reg.iter().next_back().map(|(id, d)| (id, d.key)),
            Some((BlockStateId::new(u16::MAX), "zc:last_valid"))
        );
    }

    #[test]
    fn type_sizes_match_documented_layout() {
        assert_eq!(size_of::<BlockStateId>(), 2);
        assert_eq!(size_of::<RenderLayer>(), 1);
        assert_eq!(size_of::<BlockShape>(), 1);
        assert_eq!(size_of::<ToolTag>(), 1);
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(size_of::<BlockDef>(), 72); // + Phase-0 BlockProps row
            assert_eq!(size_of::<Registry>(), 64);
        }
    }
}
