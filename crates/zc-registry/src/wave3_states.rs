//! Append-only Wave 3 block state variants (`BlockStateId` `4453..4498`) and
//! `const fn` classification/state-mapping helpers for block entities:
//!
//! - Lit states for `furnace`, `blast_furnace`, and `smoker` (emission 13).
//! - `composter` fill levels `1..=8` (base `COMPOSTER` is level `0`).
//! - `respawn_anchor` charge levels `1..=4` (base `RESPAWN_ANCHOR` is `0`, emission 3/7/11/15).
//! - `beehive` and `bee_nest` honey levels `1..=5` (base is `0`).
//! - `hopper` horizontal facings (`North`, `South`, `West`, `East`; base `HOPPER` is `Down`).
//! - `dispenser`, `dropper`, and `crafter` 6-way facings (base is `North`).

use crate::{
    builtin, face_mask, BlockDef, BlockProps, BlockShape, BlockStateId, RenderLayer, ToolTag,
};

/// First `BlockStateId` allocated by Wave 3 (immediately after Wave 2's `4452`).
pub const WAVE3_STATE_FIRST: u16 = 4453;

/// Number of Wave 3 appended states.
pub const WAVE3_STATE_COUNT: usize = 44;

// ---------------------------------------------------------------------------
// Appended Wave 3 state constants (strictly append-only)
// ---------------------------------------------------------------------------

/// Lit furnace state (emission 13).
pub const FURNACE_LIT: BlockStateId = BlockStateId::new(WAVE3_STATE_FIRST);
/// Lit blast furnace state (emission 13).
pub const BLAST_FURNACE_LIT: BlockStateId = BlockStateId::new(WAVE3_STATE_FIRST + 1);
/// Lit smoker state (emission 13).
pub const SMOKER_LIT: BlockStateId = BlockStateId::new(WAVE3_STATE_FIRST + 2);

const COMPOSTER_BASE_APP: u16 = WAVE3_STATE_FIRST + 3; // 8 states (levels 1..=8)
const ANCHOR_BASE_APP: u16 = COMPOSTER_BASE_APP + 8; // 4 states (charges 1..=4)
const BEEHIVE_BASE_APP: u16 = ANCHOR_BASE_APP + 4; // 5 states (honey 1..=5)
const BEENEST_BASE_APP: u16 = BEEHIVE_BASE_APP + 5; // 5 states (honey 1..=5)
const HOPPER_BASE_APP: u16 = BEENEST_BASE_APP + 5; // 4 states (N,S,W,E)
const DISPENSER_BASE_APP: u16 = HOPPER_BASE_APP + 4; // 5 states (D,U,S,W,E)
const DROPPER_BASE_APP: u16 = DISPENSER_BASE_APP + 5; // 5 states (D,U,S,W,E)
const CRAFTER_BASE_APP: u16 = DROPPER_BASE_APP + 5; // 5 states (D,U,S,W,E)

const _: () =
    assert!((CRAFTER_BASE_APP + 5) as usize == WAVE3_STATE_FIRST as usize + WAVE3_STATE_COUNT);

/// Kind of smelting furnace block.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FurnaceKind {
    /// Regular furnace (200 ticks/item, all smelting recipes).
    Furnace,
    /// Blast furnace (100 ticks/item, ores & metals).
    BlastFurnace,
    /// Smoker (100 ticks/item, food).
    Smoker,
}

/// Returns `(FurnaceKind, lit)` if `id` is a furnace, blast furnace, or smoker.
#[must_use]
pub const fn furnace_props(id: BlockStateId) -> Option<(FurnaceKind, bool)> {
    match id.get() {
        x if x == builtin::FURNACE.get() => Some((FurnaceKind::Furnace, false)),
        x if x == FURNACE_LIT.get() => Some((FurnaceKind::Furnace, true)),
        x if x == builtin::BLAST_FURNACE.get() => Some((FurnaceKind::BlastFurnace, false)),
        x if x == BLAST_FURNACE_LIT.get() => Some((FurnaceKind::BlastFurnace, true)),
        x if x == builtin::SMOKER.get() => Some((FurnaceKind::Smoker, false)),
        x if x == SMOKER_LIT.get() => Some((FurnaceKind::Smoker, true)),
        _ => None,
    }
}

/// Returns the `BlockStateId` for `kind` with the requested `lit` state.
#[must_use]
pub const fn furnace_state(kind: FurnaceKind, lit: bool) -> BlockStateId {
    match (kind, lit) {
        (FurnaceKind::Furnace, false) => builtin::FURNACE,
        (FurnaceKind::Furnace, true) => FURNACE_LIT,
        (FurnaceKind::BlastFurnace, false) => builtin::BLAST_FURNACE,
        (FurnaceKind::BlastFurnace, true) => BLAST_FURNACE_LIT,
        (FurnaceKind::Smoker, false) => builtin::SMOKER,
        (FurnaceKind::Smoker, true) => SMOKER_LIT,
    }
}

/// Returns `true` if `id` is any furnace, blast furnace, or smoker state.
#[must_use]
pub const fn is_furnace_like(id: BlockStateId) -> bool {
    furnace_props(id).is_some()
}

/// Returns composter fill level (`0..=8`) if `id` is a composter state.
#[must_use]
pub const fn composter_level(id: BlockStateId) -> Option<u8> {
    let r = id.get();
    if r == builtin::COMPOSTER.get() {
        return Some(0);
    }
    if r >= COMPOSTER_BASE_APP && r < COMPOSTER_BASE_APP + 8 {
        return Some((r - COMPOSTER_BASE_APP + 1) as u8);
    }
    None
}

/// Returns the composter `BlockStateId` for `level` (clamped to `0..=8`).
#[must_use]
pub const fn composter_state(level: u8) -> BlockStateId {
    if level == 0 {
        builtin::COMPOSTER
    } else {
        let clamped = if level > 8 { 8 } else { level };
        BlockStateId::new(COMPOSTER_BASE_APP + (clamped - 1) as u16)
    }
}

/// Returns `true` if `id` is any composter state.
#[must_use]
pub const fn is_composter(id: BlockStateId) -> bool {
    composter_level(id).is_some()
}

/// Returns respawn anchor charge count (`0..=4`) if `id` is a respawn anchor state.
#[must_use]
pub const fn respawn_anchor_charges(id: BlockStateId) -> Option<u8> {
    let r = id.get();
    if r == builtin::RESPAWN_ANCHOR.get() {
        return Some(0);
    }
    if r >= ANCHOR_BASE_APP && r < ANCHOR_BASE_APP + 4 {
        return Some((r - ANCHOR_BASE_APP + 1) as u8);
    }
    None
}

/// Returns the respawn anchor `BlockStateId` for `charges` (clamped to `0..=4`).
#[must_use]
pub const fn respawn_anchor_state(charges: u8) -> BlockStateId {
    if charges == 0 {
        builtin::RESPAWN_ANCHOR
    } else {
        let clamped = if charges > 4 { 4 } else { charges };
        BlockStateId::new(ANCHOR_BASE_APP + (clamped - 1) as u16)
    }
}

/// Returns `true` if `id` is any respawn anchor state.
#[must_use]
pub const fn is_respawn_anchor(id: BlockStateId) -> bool {
    respawn_anchor_charges(id).is_some()
}

/// Returns `(is_natural_nest, honey_level)` (`0..=5`) if `id` is a beehive or bee nest.
#[must_use]
pub const fn beehive_props(id: BlockStateId) -> Option<(bool, u8)> {
    let r = id.get();
    if r == builtin::BEEHIVE.get() {
        return Some((false, 0));
    }
    if r >= BEEHIVE_BASE_APP && r < BEEHIVE_BASE_APP + 5 {
        return Some((false, (r - BEEHIVE_BASE_APP + 1) as u8));
    }
    if r == builtin::BEE_NEST.get() {
        return Some((true, 0));
    }
    if r >= BEENEST_BASE_APP && r < BEENEST_BASE_APP + 5 {
        return Some((true, (r - BEENEST_BASE_APP + 1) as u8));
    }
    None
}

/// Returns the beehive or bee nest `BlockStateId` for `is_natural_nest` and `honey_level` (`0..=5`).
#[must_use]
pub const fn beehive_state(is_natural_nest: bool, honey_level: u8) -> BlockStateId {
    let clamped = if honey_level > 5 { 5 } else { honey_level };
    if is_natural_nest {
        if clamped == 0 {
            builtin::BEE_NEST
        } else {
            BlockStateId::new(BEENEST_BASE_APP + (clamped - 1) as u16)
        }
    } else if clamped == 0 {
        builtin::BEEHIVE
    } else {
        BlockStateId::new(BEEHIVE_BASE_APP + (clamped - 1) as u16)
    }
}

/// Returns `true` if `id` is a beehive or bee nest.
#[must_use]
pub const fn is_beehive_or_nest(id: BlockStateId) -> bool {
    beehive_props(id).is_some()
}

// Direction index convention matching `zc_world::Direction::index()`:
// 0 = PosY (Up), 1 = NegY (Down), 2 = NegZ (North), 3 = PosZ (South), 4 = NegX (West), 5 = PosX (East).

/// Returns hopper output direction index (`1=Down, 2=North, 3=South, 4=West, 5=East`).
#[must_use]
pub const fn hopper_facing(id: BlockStateId) -> Option<u8> {
    let r = id.get();
    if r == builtin::HOPPER.get() {
        return Some(1); // Down
    }
    if r >= HOPPER_BASE_APP && r < HOPPER_BASE_APP + 4 {
        return Some((r - HOPPER_BASE_APP + 2) as u8);
    }
    None
}

/// Returns hopper `BlockStateId` for direction index (`1=Down`, `2..=5` horizontal; `0=Up` maps to `Down`).
#[must_use]
pub const fn hopper_state(dir_idx: u8) -> BlockStateId {
    match dir_idx {
        2..=5 => BlockStateId::new(HOPPER_BASE_APP + (dir_idx - 2) as u16),
        _ => builtin::HOPPER,
    }
}

/// Returns `true` if `id` is any hopper state.
#[must_use]
pub const fn is_hopper(id: BlockStateId) -> bool {
    hopper_facing(id).is_some()
}

const fn six_way_facing(id: BlockStateId, base: BlockStateId, app: u16) -> Option<u8> {
    let r = id.get();
    if r == base.get() {
        return Some(2); // North
    }
    if r >= app && r < app + 5 {
        let off = (r - app) as u8;
        return Some(match off {
            0 => 1, // Down
            1 => 0, // Up
            2 => 3, // South
            3 => 4, // West
            _ => 5, // East
        });
    }
    None
}

const fn six_way_state(dir_idx: u8, base: BlockStateId, app: u16) -> BlockStateId {
    match dir_idx {
        1 => BlockStateId::new(app),
        0 => BlockStateId::new(app + 1),
        3 => BlockStateId::new(app + 2),
        4 => BlockStateId::new(app + 3),
        5 => BlockStateId::new(app + 4),
        _ => base,
    }
}

/// Returns dispenser facing direction index (`0..=5`).
#[must_use]
pub const fn dispenser_facing(id: BlockStateId) -> Option<u8> {
    six_way_facing(id, builtin::DISPENSER, DISPENSER_BASE_APP)
}

/// Returns dispenser `BlockStateId` for facing direction index (`0..=5`).
#[must_use]
pub const fn dispenser_state(dir_idx: u8) -> BlockStateId {
    six_way_state(dir_idx, builtin::DISPENSER, DISPENSER_BASE_APP)
}

/// Returns `true` if `id` is any dispenser state.
#[must_use]
pub const fn is_dispenser(id: BlockStateId) -> bool {
    dispenser_facing(id).is_some()
}

/// Returns dropper facing direction index (`0..=5`).
#[must_use]
pub const fn dropper_facing(id: BlockStateId) -> Option<u8> {
    six_way_facing(id, builtin::DROPPER, DROPPER_BASE_APP)
}

/// Returns dropper `BlockStateId` for facing direction index (`0..=5`).
#[must_use]
pub const fn dropper_state(dir_idx: u8) -> BlockStateId {
    six_way_state(dir_idx, builtin::DROPPER, DROPPER_BASE_APP)
}

/// Returns `true` if `id` is any dropper state.
#[must_use]
pub const fn is_dropper(id: BlockStateId) -> bool {
    dropper_facing(id).is_some()
}

/// Returns crafter facing direction index (`0..=5`).
#[must_use]
pub const fn crafter_facing(id: BlockStateId) -> Option<u8> {
    six_way_facing(id, builtin::CRAFTER, CRAFTER_BASE_APP)
}

/// Returns crafter `BlockStateId` for facing direction index (`0..=5`).
#[must_use]
pub const fn crafter_state(dir_idx: u8) -> BlockStateId {
    six_way_state(dir_idx, builtin::CRAFTER, CRAFTER_BASE_APP)
}

/// Returns `true` if `id` is any crafter state.
#[must_use]
pub const fn is_crafter(id: BlockStateId) -> bool {
    crafter_facing(id).is_some()
}

// ---------------------------------------------------------------------------
// Classification helpers for Wave 3 block families
// ---------------------------------------------------------------------------

/// Returns `true` if `id` is a chest, trapped chest, or copper chest.
#[must_use]
pub const fn is_chest_like(id: BlockStateId) -> bool {
    let r = id.get();
    r == builtin::CHEST.get()
        || r == builtin::TRAPPED_CHEST.get()
        || (r >= builtin::COPPER_CHEST.get() && r <= builtin::WAXED_OXIDIZED_COPPER_CHEST.get())
}

/// Returns `true` if `id` is any shulker box (undyed or 16 dyed colors).
#[must_use]
pub const fn is_shulker_box(id: BlockStateId) -> bool {
    let r = id.get();
    r == builtin::SHULKER_BOX.get()
        || (r >= builtin::WHITE_SHULKER_BOX.get() && r <= builtin::BLACK_SHULKER_BOX.get())
}

/// Returns `true` if `id` is any anvil damage stage (`ANVIL`, `CHIPPED_ANVIL`, `DAMAGED_ANVIL`).
#[must_use]
pub const fn is_anvil(id: BlockStateId) -> bool {
    let r = id.get();
    r == builtin::ANVIL.get()
        || r == builtin::CHIPPED_ANVIL.get()
        || r == builtin::DAMAGED_ANVIL.get()
}

/// Returns the next damaged anvil state (`ANVIL -> CHIPPED -> DAMAGED -> AIR`).
#[must_use]
pub const fn anvil_next_damaged(id: BlockStateId) -> Option<BlockStateId> {
    let r = id.get();
    if r == builtin::ANVIL.get() {
        Some(builtin::CHIPPED_ANVIL)
    } else if r == builtin::CHIPPED_ANVIL.get() {
        Some(builtin::DAMAGED_ANVIL)
    } else if r == builtin::DAMAGED_ANVIL.get() {
        Some(BlockStateId::AIR)
    } else {
        None
    }
}

/// Returns `true` if `id` is any standing, wall, hanging, or wall-hanging sign (48 variants).
#[must_use]
pub const fn is_sign_any(id: BlockStateId) -> bool {
    let r = id.get();
    r >= builtin::OAK_HANGING_SIGN.get() && r <= builtin::WARPED_WALL_SIGN.get()
}

/// Returns `true` if `id` is any standing or wall banner (32 variants).
#[must_use]
pub const fn is_banner_any(id: BlockStateId) -> bool {
    let r = id.get();
    r >= builtin::WHITE_BANNER.get() && r <= builtin::BLACK_WALL_BANNER.get()
}

/// Returns `true` if `id` is any colored bed (16 variants).
#[must_use]
pub const fn is_bed_any(id: BlockStateId) -> bool {
    let r = id.get();
    r >= builtin::WHITE_BED.get() && r <= builtin::BLACK_BED.get()
}

/// Returns `true` if `id` is a valid beacon pyramid base block.
#[must_use]
pub const fn is_beacon_base_block(id: BlockStateId) -> bool {
    let r = id.get();
    r == builtin::IRON_BLOCK.get()
        || r == builtin::GOLD_BLOCK.get()
        || r == builtin::EMERALD_BLOCK.get()
        || r == builtin::DIAMOND_BLOCK.get()
        || r == builtin::NETHERITE_BLOCK.get()
}

/// Returns `true` if `id` is a valid conduit frame block (prismarine variants or sea lantern).
#[must_use]
pub const fn is_conduit_frame_block(id: BlockStateId) -> bool {
    let r = id.get();
    r == builtin::PRISMARINE.get()
        || r == builtin::PRISMARINE_BRICKS.get()
        || r == builtin::DARK_PRISMARINE.get()
        || r == builtin::SEA_LANTERN.get()
}

/// Returns `true` if `id` owns a block entity that should not be pushed by pistons.
#[must_use]
pub const fn is_wave3_block_entity_block(id: BlockStateId) -> bool {
    let r = id.get();
    is_chest_like(id)
        || r == builtin::BARREL.get()
        || r == builtin::ENDER_CHEST.get()
        || is_hopper(id)
        || is_dispenser(id)
        || is_dropper(id)
        || is_crafter(id)
        || r == builtin::DECORATED_POT.get()
        || is_furnace_like(id)
        || r == builtin::BREWING_STAND.get()
        || r == builtin::ENCHANTING_TABLE.get()
        || r == builtin::LECTERN.get()
        || r == builtin::JUKEBOX.get()
        || r == builtin::BEACON.get()
        || r == builtin::CONDUIT.get()
        || is_beehive_or_nest(id)
        || is_sign_any(id)
        || is_banner_any(id)
}

/// Maps any appended Wave 3 `BlockStateId` (`4453..4498`) back to its canonical
/// base state so meshing/texturing resolves cleanly.
#[must_use]
pub const fn wave3_base_state(id: BlockStateId) -> Option<BlockStateId> {
    let r = id.get();
    if r < WAVE3_STATE_FIRST || r >= WAVE3_STATE_FIRST + WAVE3_STATE_COUNT as u16 {
        return None;
    }
    if r == FURNACE_LIT.get() {
        return Some(builtin::FURNACE);
    }
    if r == BLAST_FURNACE_LIT.get() {
        return Some(builtin::BLAST_FURNACE);
    }
    if r == SMOKER_LIT.get() {
        return Some(builtin::SMOKER);
    }
    if r >= COMPOSTER_BASE_APP && r < COMPOSTER_BASE_APP + 8 {
        return Some(builtin::COMPOSTER);
    }
    if r >= ANCHOR_BASE_APP && r < ANCHOR_BASE_APP + 4 {
        return Some(builtin::RESPAWN_ANCHOR);
    }
    if r >= BEEHIVE_BASE_APP && r < BEEHIVE_BASE_APP + 5 {
        return Some(builtin::BEEHIVE);
    }
    if r >= BEENEST_BASE_APP && r < BEENEST_BASE_APP + 5 {
        return Some(builtin::BEE_NEST);
    }
    if r >= HOPPER_BASE_APP && r < HOPPER_BASE_APP + 4 {
        return Some(builtin::HOPPER);
    }
    if r >= DISPENSER_BASE_APP && r < DISPENSER_BASE_APP + 5 {
        return Some(builtin::DISPENSER);
    }
    if r >= DROPPER_BASE_APP && r < DROPPER_BASE_APP + 5 {
        return Some(builtin::DROPPER);
    }
    if r >= CRAFTER_BASE_APP && r < CRAFTER_BASE_APP + 5 {
        return Some(builtin::CRAFTER);
    }
    None
}

// ---------------------------------------------------------------------------
// Static BlockDef table for the 45 appended Wave 3 states
// ---------------------------------------------------------------------------

const fn w3_cube(key: &'static str, emission: u8, hardness: f32, tool: ToolTag) -> BlockDef {
    BlockDef {
        key,
        opacity: 15,
        emission,
        face_occlusion: face_mask::ALL,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness,
        tool,
        props: BlockProps::DEFAULT,
    }
}

const fn w3_nonfull(key: &'static str, hardness: f32, tool: ToolTag) -> BlockDef {
    BlockDef {
        key,
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::NonFull,
        has_collision: true,
        hardness,
        tool,
        props: BlockProps::DEFAULT,
    }
}

/// Static definitions for the 45 appended Wave 3 states (`4453..4498`).
pub(crate) const WAVE3_DEFS: [BlockDef; WAVE3_STATE_COUNT] = [
    // Furnaces lit (3)
    w3_cube("zc:furnace/lit", 13, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:blast_furnace/lit", 13, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:smoker/lit", 13, 3.5, ToolTag::Pickaxe),
    // Composter levels 1..=8 (8)
    w3_nonfull("zc:composter/fill_1", 0.6, ToolTag::Axe),
    w3_nonfull("zc:composter/fill_2", 0.6, ToolTag::Axe),
    w3_nonfull("zc:composter/fill_3", 0.6, ToolTag::Axe),
    w3_nonfull("zc:composter/fill_4", 0.6, ToolTag::Axe),
    w3_nonfull("zc:composter/fill_5", 0.6, ToolTag::Axe),
    w3_nonfull("zc:composter/fill_6", 0.6, ToolTag::Axe),
    w3_nonfull("zc:composter/fill_7", 0.6, ToolTag::Axe),
    w3_nonfull("zc:composter/fill_8", 0.6, ToolTag::Axe),
    // Respawn anchor charges 1..=4 (4)
    w3_cube("zc:respawn_anchor/charges_1", 3, 50.0, ToolTag::Pickaxe),
    w3_cube("zc:respawn_anchor/charges_2", 7, 50.0, ToolTag::Pickaxe),
    w3_cube("zc:respawn_anchor/charges_3", 11, 50.0, ToolTag::Pickaxe),
    w3_cube("zc:respawn_anchor/charges_4", 15, 50.0, ToolTag::Pickaxe),
    // Beehive honey 1..=5 (5)
    w3_cube("zc:beehive/honey_1", 0, 0.6, ToolTag::Axe),
    w3_cube("zc:beehive/honey_2", 0, 0.6, ToolTag::Axe),
    w3_cube("zc:beehive/honey_3", 0, 0.6, ToolTag::Axe),
    w3_cube("zc:beehive/honey_4", 0, 0.6, ToolTag::Axe),
    w3_cube("zc:beehive/honey_5", 0, 0.6, ToolTag::Axe),
    // Bee nest honey 1..=5 (5)
    w3_cube("zc:bee_nest/honey_1", 0, 0.3, ToolTag::Axe),
    w3_cube("zc:bee_nest/honey_2", 0, 0.3, ToolTag::Axe),
    w3_cube("zc:bee_nest/honey_3", 0, 0.3, ToolTag::Axe),
    w3_cube("zc:bee_nest/honey_4", 0, 0.3, ToolTag::Axe),
    w3_cube("zc:bee_nest/honey_5", 0, 0.3, ToolTag::Axe),
    // Hopper horizontal facings (4)
    w3_nonfull("zc:hopper/north", 3.0, ToolTag::Pickaxe),
    w3_nonfull("zc:hopper/south", 3.0, ToolTag::Pickaxe),
    w3_nonfull("zc:hopper/west", 3.0, ToolTag::Pickaxe),
    w3_nonfull("zc:hopper/east", 3.0, ToolTag::Pickaxe),
    // Dispenser facings (5)
    w3_cube("zc:dispenser/down", 0, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:dispenser/up", 0, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:dispenser/south", 0, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:dispenser/west", 0, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:dispenser/east", 0, 3.5, ToolTag::Pickaxe),
    // Dropper facings (5)
    w3_cube("zc:dropper/down", 0, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:dropper/up", 0, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:dropper/south", 0, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:dropper/west", 0, 3.5, ToolTag::Pickaxe),
    w3_cube("zc:dropper/east", 0, 3.5, ToolTag::Pickaxe),
    // Crafter facings (5)
    w3_cube("zc:crafter/down", 0, 1.5, ToolTag::Pickaxe),
    w3_cube("zc:crafter/up", 0, 1.5, ToolTag::Pickaxe),
    w3_cube("zc:crafter/south", 0, 1.5, ToolTag::Pickaxe),
    w3_cube("zc:crafter/west", 0, 1.5, ToolTag::Pickaxe),
    w3_cube("zc:crafter/east", 0, 1.5, ToolTag::Pickaxe),
];
