//! Wave 6 append-only block states for final god systems: end portal frame eye,
//! sculk sensor/calibrated/shrieker phases, creaking heart day/night, dried ghast
//! hydration/waterlogging, trial spawner & vault phases, nether portal Z-axis,
//! moving piston render states, and waterlogged heavy core.

use crate::{face_mask, BlockDef, BlockProps, BlockShape, BlockStateId, RenderLayer, ToolTag};

/// First `BlockStateId` reserved for Wave 6 states (`5535`, immediately after Wave 5).
pub const WAVE6_STATE_FIRST: u16 = 5535;
/// Total number of Wave 6 appended states (`29`).
pub const WAVE6_STATE_COUNT: usize = 29;

/// End portal frame with Eye of Ender inserted.
pub const END_PORTAL_FRAME_EYE: BlockStateId = BlockStateId::new(5535);

/// Sculk sensor in active phase (emitting redstone).
pub const SCULK_SENSOR_ACTIVE: BlockStateId = BlockStateId::new(5536);
/// Sculk sensor in cooldown phase.
pub const SCULK_SENSOR_COOLDOWN: BlockStateId = BlockStateId::new(5537);
/// Calibrated sculk sensor in active phase.
pub const CALIBRATED_SCULK_SENSOR_ACTIVE: BlockStateId = BlockStateId::new(5538);
/// Calibrated sculk sensor in cooldown phase.
pub const CALIBRATED_SCULK_SENSOR_COOLDOWN: BlockStateId = BlockStateId::new(5539);

/// Sculk shrieker actively shrieking (cannot summon).
pub const SCULK_SHRIEKER_SHRIEKING: BlockStateId = BlockStateId::new(5540);
/// Sculk shrieker that can summon a Warden (idle).
pub const SCULK_SHRIEKER_CAN_SUMMON: BlockStateId = BlockStateId::new(5541);
/// Sculk shrieker that can summon a Warden (actively shrieking).
pub const SCULK_SHRIEKER_CAN_SUMMON_SHRIEKING: BlockStateId = BlockStateId::new(5542);

/// Creaking heart awake (active at night between two pale oak logs).
pub const CREAKING_HEART_AWAKE: BlockStateId = BlockStateId::new(5543);
/// Creaking heart dormant (between two pale oak logs during day).
pub const CREAKING_HEART_DORMANT: BlockStateId = BlockStateId::new(5544);

/// Dried ghast dry hydration stages `1..=3` (`0` is base `DRIED_GHAST = 1553`).
pub const DRIED_GHAST_HYDRATION_1: BlockStateId = BlockStateId::new(5545);
/// Dried ghast dry hydration stage 2.
pub const DRIED_GHAST_HYDRATION_2: BlockStateId = BlockStateId::new(5546);
/// Dried ghast dry hydration stage 3.
pub const DRIED_GHAST_HYDRATION_3: BlockStateId = BlockStateId::new(5547);
/// Dried ghast waterlogged hydration stages `0..=3`.
pub const DRIED_GHAST_WL_0: BlockStateId = BlockStateId::new(5548);
/// Dried ghast waterlogged hydration stage 1.
pub const DRIED_GHAST_WL_1: BlockStateId = BlockStateId::new(5549);
/// Dried ghast waterlogged hydration stage 2.
pub const DRIED_GHAST_WL_2: BlockStateId = BlockStateId::new(5550);
/// Dried ghast waterlogged hydration stage 3 (ready to hatch).
pub const DRIED_GHAST_WL_3: BlockStateId = BlockStateId::new(5551);

/// Trial spawner active (spawning wave).
pub const TRIAL_SPAWNER_ACTIVE: BlockStateId = BlockStateId::new(5552);
/// Trial spawner ejecting reward.
pub const TRIAL_SPAWNER_EJECTING: BlockStateId = BlockStateId::new(5553);
/// Trial spawner on cooldown.
pub const TRIAL_SPAWNER_COOLDOWN: BlockStateId = BlockStateId::new(5554);
/// Trial spawner ominous active.
pub const TRIAL_SPAWNER_OMINOUS_ACTIVE: BlockStateId = BlockStateId::new(5555);

/// Vault active (player with key nearby).
pub const VAULT_ACTIVE: BlockStateId = BlockStateId::new(5556);
/// Vault unlocking.
pub const VAULT_UNLOCKING: BlockStateId = BlockStateId::new(5557);
/// Vault ejecting loot.
pub const VAULT_EJECTING: BlockStateId = BlockStateId::new(5558);
/// Ominous vault active.
pub const VAULT_OMINOUS_ACTIVE: BlockStateId = BlockStateId::new(5559);

/// Nether portal pane oriented along the Z axis (`NETHER_PORTAL = 1399` is X axis).
pub const NETHER_PORTAL_Z: BlockStateId = BlockStateId::new(5560);

/// Moving piston render state (extending).
pub const MOVING_PISTON_EXTENDING: BlockStateId = BlockStateId::new(5561);
/// Moving piston render state (retracting).
pub const MOVING_PISTON_RETRACTING: BlockStateId = BlockStateId::new(5562);

/// Waterlogged heavy core.
pub const HEAVY_CORE_WATERLOGGED: BlockStateId = BlockStateId::new(5563);

#[allow(clippy::too_many_arguments)]
const fn w6_def(
    key: &'static str,
    opacity: u8,
    emission: u8,
    face_occlusion: u8,
    render_layer: RenderLayer,
    shape: BlockShape,
    has_collision: bool,
    hardness: f32,
    blast_resistance: f32,
) -> BlockDef {
    let mut props = BlockProps::DEFAULT;
    props.blast_resistance = blast_resistance;
    BlockDef {
        key,
        opacity,
        emission,
        face_occlusion,
        render_layer,
        shape,
        has_collision,
        hardness,
        tool: ToolTag::Pickaxe,
        props,
    }
}

/// Static definitions for all 29 Wave 6 appended states (`5535..=5563`).
pub const WAVE6_DEFS: [BlockDef; WAVE6_STATE_COUNT] = [
    // 5535: end_portal_frame[eye=true]
    w6_def(
        "zc:end_portal_frame/eye",
        1,
        1,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        -1.0,
        3_600_000.0,
    ),
    // 5536..=5539: sculk sensor & calibrated sculk sensor phases
    w6_def(
        "zc:sculk_sensor/active",
        1,
        1,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        1.5,
        1.5,
    ),
    w6_def(
        "zc:sculk_sensor/cooldown",
        1,
        1,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        1.5,
        1.5,
    ),
    w6_def(
        "zc:calibrated_sculk_sensor/active",
        1,
        1,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        1.5,
        1.5,
    ),
    w6_def(
        "zc:calibrated_sculk_sensor/cooldown",
        1,
        1,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        1.5,
        1.5,
    ),
    // 5540..=5542: sculk shrieker phases
    w6_def(
        "zc:sculk_shrieker/shrieking",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        3.0,
        3.0,
    ),
    w6_def(
        "zc:sculk_shrieker/can_summon",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        3.0,
        3.0,
    ),
    w6_def(
        "zc:sculk_shrieker/can_summon_shrieking",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        3.0,
        3.0,
    ),
    // 5543..=5544: creaking heart awake / dormant
    w6_def(
        "zc:creaking_heart/awake",
        15,
        0,
        face_mask::ALL,
        RenderLayer::Opaque,
        BlockShape::FullCube,
        true,
        10.0,
        10.0,
    ),
    w6_def(
        "zc:creaking_heart/dormant",
        15,
        0,
        face_mask::ALL,
        RenderLayer::Opaque,
        BlockShape::FullCube,
        true,
        10.0,
        10.0,
    ),
    // 5545..=5551: dried ghast hydration & waterlogged variants
    w6_def(
        "zc:dried_ghast/hydration_1",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        0.5,
        0.5,
    ),
    w6_def(
        "zc:dried_ghast/hydration_2",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        0.5,
        0.5,
    ),
    w6_def(
        "zc:dried_ghast/hydration_3",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        0.5,
        0.5,
    ),
    w6_def(
        "zc:dried_ghast/waterlogged_0",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        0.5,
        0.5,
    ),
    w6_def(
        "zc:dried_ghast/waterlogged_1",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        0.5,
        0.5,
    ),
    w6_def(
        "zc:dried_ghast/waterlogged_2",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        0.5,
        0.5,
    ),
    w6_def(
        "zc:dried_ghast/waterlogged_3",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        0.5,
        0.5,
    ),
    // 5552..=5555: trial spawner states
    w6_def(
        "zc:trial_spawner/active",
        1,
        8,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::FullCube,
        true,
        50.0,
        50.0,
    ),
    w6_def(
        "zc:trial_spawner/ejecting",
        1,
        8,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::FullCube,
        true,
        50.0,
        50.0,
    ),
    w6_def(
        "zc:trial_spawner/cooldown",
        1,
        4,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::FullCube,
        true,
        50.0,
        50.0,
    ),
    w6_def(
        "zc:trial_spawner/ominous_active",
        1,
        8,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::FullCube,
        true,
        50.0,
        50.0,
    ),
    // 5556..=5559: vault states
    w6_def(
        "zc:vault/active",
        1,
        12,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::FullCube,
        true,
        50.0,
        50.0,
    ),
    w6_def(
        "zc:vault/unlocking",
        1,
        12,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::FullCube,
        true,
        50.0,
        50.0,
    ),
    w6_def(
        "zc:vault/ejecting",
        1,
        12,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::FullCube,
        true,
        50.0,
        50.0,
    ),
    w6_def(
        "zc:vault/ominous_active",
        1,
        12,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::FullCube,
        true,
        50.0,
        50.0,
    ),
    // 5560: nether_portal[axis=z]
    w6_def(
        "zc:nether_portal/z",
        0,
        11,
        face_mask::NONE,
        RenderLayer::Translucent,
        BlockShape::NonFull,
        false,
        -1.0,
        0.0,
    ),
    // 5561..=5562: moving_piston extending / retracting
    w6_def(
        "zc:moving_piston/extending",
        0,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        false,
        -1.0,
        0.0,
    ),
    w6_def(
        "zc:moving_piston/retracting",
        0,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        false,
        -1.0,
        0.0,
    ),
    // 5563: heavy_core[waterlogged=true]
    w6_def(
        "zc:heavy_core/waterlogged",
        1,
        0,
        face_mask::NONE,
        RenderLayer::Cutout,
        BlockShape::NonFull,
        true,
        10.0,
        30.0,
    ),
];

/// Returns `(calibrated, phase)` for sculk sensor states (`phase`: `0 = inactive`, `1 = active`, `2 = cooldown`).
#[must_use]
pub const fn sculk_sensor_props(id: BlockStateId) -> Option<(bool, u8)> {
    match id.get() {
        1657 => Some((false, 0)),
        5536 => Some((false, 1)),
        5537 => Some((false, 2)),
        1658 => Some((true, 0)),
        5538 => Some((true, 1)),
        5539 => Some((true, 2)),
        _ => None,
    }
}

/// Constructs a sculk sensor or calibrated sculk sensor state from `(calibrated, phase)`.
#[must_use]
pub const fn sculk_sensor_state(calibrated: bool, phase: u8) -> BlockStateId {
    match (calibrated, phase) {
        (false, 0) => BlockStateId::new(1657),
        (false, 1) => SCULK_SENSOR_ACTIVE,
        (false, _) => SCULK_SENSOR_COOLDOWN,
        (true, 0) => BlockStateId::new(1658),
        (true, 1) => CALIBRATED_SCULK_SENSOR_ACTIVE,
        (true, _) => CALIBRATED_SCULK_SENSOR_COOLDOWN,
    }
}

/// Returns `(can_summon, shrieking)` for sculk shrieker states.
#[must_use]
pub const fn sculk_shrieker_props(id: BlockStateId) -> Option<(bool, bool)> {
    match id.get() {
        1661 => Some((false, false)),
        5540 => Some((false, true)),
        5541 => Some((true, false)),
        5542 => Some((true, true)),
        _ => None,
    }
}

/// Constructs a sculk shrieker state from `(can_summon, shrieking)`.
#[must_use]
pub const fn sculk_shrieker_state(can_summon: bool, shrieking: bool) -> BlockStateId {
    match (can_summon, shrieking) {
        (false, false) => BlockStateId::new(1661),
        (false, true) => SCULK_SHRIEKER_SHRIEKING,
        (true, false) => SCULK_SHRIEKER_CAN_SUMMON,
        (true, true) => SCULK_SHRIEKER_CAN_SUMMON_SHRIEKING,
    }
}

/// Returns `(hydration: 0..=3, waterlogged)` for dried ghast states.
#[must_use]
pub const fn dried_ghast_props(id: BlockStateId) -> Option<(u8, bool)> {
    match id.get() {
        1553 => Some((0, false)),
        5545 => Some((1, false)),
        5546 => Some((2, false)),
        5547 => Some((3, false)),
        5548 => Some((0, true)),
        5549 => Some((1, true)),
        5550 => Some((2, true)),
        5551 => Some((3, true)),
        _ => None,
    }
}

/// Constructs a dried ghast state from `(hydration: 0..=3, waterlogged)`.
#[must_use]
pub const fn dried_ghast_state(hydration: u8, waterlogged: bool) -> BlockStateId {
    let h = if hydration > 3 { 3 } else { hydration };
    match (h, waterlogged) {
        (0, false) => BlockStateId::new(1553),
        (1, false) => DRIED_GHAST_HYDRATION_1,
        (2, false) => DRIED_GHAST_HYDRATION_2,
        (_, false) => DRIED_GHAST_HYDRATION_3,
        (0, true) => DRIED_GHAST_WL_0,
        (1, true) => DRIED_GHAST_WL_1,
        (2, true) => DRIED_GHAST_WL_2,
        (_, true) => DRIED_GHAST_WL_3,
    }
}

/// Returns `true` if `id` is any nether portal state (X-axis or Z-axis).
#[must_use]
pub const fn is_nether_portal(id: BlockStateId) -> bool {
    id.get() == 1399 || id.get() == NETHER_PORTAL_Z.get()
}

/// Returns `true` if `id` is any moving piston state.
#[must_use]
pub const fn is_moving_piston(id: BlockStateId) -> bool {
    id.get() == 1380
        || id.get() == MOVING_PISTON_EXTENDING.get()
        || id.get() == MOVING_PISTON_RETRACTING.get()
}

/// Returns `true` if `id` is a Wave 6 waterlogged state (`DRIED_GHAST_WL_*` or `HEAVY_CORE_WATERLOGGED`).
#[must_use]
pub const fn is_wave6_waterlogged(id: BlockStateId) -> bool {
    let r = id.get();
    (r >= DRIED_GHAST_WL_0.get() && r <= DRIED_GHAST_WL_3.get())
        || r == HEAVY_CORE_WATERLOGGED.get()
}

/// Toggles waterlogging on Wave 6 waterloggable blocks (`DRIED_GHAST`, `HEAVY_CORE`).
#[must_use]
pub const fn wave6_waterlog_state(id: BlockStateId, waterlogged: bool) -> Option<BlockStateId> {
    if let Some((h, _)) = dried_ghast_props(id) {
        return Some(dried_ghast_state(h, waterlogged));
    }
    if id.get() == 1713 || id.get() == HEAVY_CORE_WATERLOGGED.get() {
        return Some(if waterlogged {
            HEAVY_CORE_WATERLOGGED
        } else {
            BlockStateId::new(1713)
        });
    }
    None
}

/// Maps any Wave 6 appended state back to its canonical base state for tile/shape lookup.
#[must_use]
pub const fn wave6_base_state(id: BlockStateId) -> BlockStateId {
    let r = id.get();
    if r < WAVE6_STATE_FIRST {
        return id;
    }
    match r {
        5535 => BlockStateId::new(1438),        // END_PORTAL_FRAME
        5536 | 5537 => BlockStateId::new(1657), // SCULK_SENSOR
        5538 | 5539 => BlockStateId::new(1658), // CALIBRATED_SCULK_SENSOR
        5540..=5542 => BlockStateId::new(1661), // SCULK_SHRIEKER
        5543 | 5544 => BlockStateId::new(864),  // CREAKING_HEART
        5545..=5551 => BlockStateId::new(1553), // DRIED_GHAST
        5552..=5555 => BlockStateId::new(1711), // TRIAL_SPAWNER
        5556..=5559 => BlockStateId::new(1712), // VAULT
        5560 => BlockStateId::new(1399),        // NETHER_PORTAL
        5561 | 5562 => BlockStateId::new(1380), // MOVING_PISTON
        5563 => BlockStateId::new(1713),        // HEAVY_CORE
        _ => id,
    }
}
