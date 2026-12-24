//! Player state, movement mode, and default creative hotbar palette.

use crate::input::{clamp_pitch, look_direction};
use zc_physics::constants::PLAYER_EYE_HEIGHT;
use zc_physics::{Aabb, Vec3};
use zc_registry::{builtin, BlockStateId};

/// Number of hotbar slots available to the player.
pub const HOTBAR_SIZE: usize = 9;

/// Default creative hotbar palette using built-in [`zc_registry::builtin`] states.
pub const DEFAULT_HOTBAR: [BlockStateId; HOTBAR_SIZE] = [
    builtin::GRASS_BLOCK,
    builtin::DIRT,
    builtin::STONE,
    builtin::WATER,
    builtin::LEVER_OFF,
    builtin::REDSTONE_WIRE_0,
    builtin::COMMAND_BLOCK_FIRST,
    // Retracted normal piston; placement reorients it to the look
    // direction (facing stored here is only the hotbar placeholder).
    builtin::PISTON_BASE_FIRST,
    builtin::TNT,
];

/// Player movement mode.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum MoveMode {
    /// Gravity-affected ground, air, and fluid movement.
    #[default]
    Walk,
    /// Gravity-free 3D creative flight.
    Fly,
}

/// Authoritative simulation state of the player.
///
/// Position uses `zc-physics`'s feet-centre convention: `(feet.x, feet.z)` is
/// horizontal centre and `feet.y` is the bottom of the player's AABB.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PlayerState {
    /// Feet-centre position in world blocks.
    pub feet: Vec3,
    /// Current velocity in blocks per second.
    pub velocity: Vec3,
    /// Horizontal look angle in radians (`0.0` = `-Z` North, `+PI/2` = `+X` East).
    pub yaw: f64,
    /// Vertical look angle in radians (clamped to `[-MAX_PITCH, MAX_PITCH]`).
    pub pitch: f64,
    /// Whether the player is supported on a solid surface.
    pub on_ground: bool,
    /// Current movement mode (`Walk` or `Fly`).
    pub mode: MoveMode,
    /// Active hotbar index in `0..HOTBAR_SIZE`.
    pub selected_slot: u8,
    /// Nine creative block states bound to the hotbar.
    pub hotbar: [BlockStateId; HOTBAR_SIZE],
}

impl PlayerState {
    /// Spawns a player at the given feet-centre position in [`MoveMode::Walk`]
    /// with zero velocity, facing `-Z` (North), and the [`DEFAULT_HOTBAR`] palette.
    #[must_use]
    pub const fn spawn(feet: Vec3) -> Self {
        Self {
            feet,
            velocity: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            on_ground: false,
            mode: MoveMode::Walk,
            selected_slot: 0,
            hotbar: DEFAULT_HOTBAR,
        }
    }

    /// Returns the player's world-space collision AABB from [`Self::feet`].
    #[must_use]
    pub fn aabb(&self) -> Aabb {
        Aabb::from_player_feet(self.feet)
    }

    /// Returns the player's eye position (`feet + (0, PLAYER_EYE_HEIGHT, 0)`).
    #[must_use]
    pub fn eye_position(&self) -> Vec3 {
        Vec3::new(self.feet.x, self.feet.y + PLAYER_EYE_HEIGHT, self.feet.z)
    }

    /// Returns the unit 3D look direction from `(self.yaw, self.pitch)`.
    #[must_use]
    pub fn look_direction(&self) -> Vec3 {
        look_direction(self.yaw, self.pitch)
    }

    /// Returns the [`BlockStateId`] in the currently selected hotbar slot.
    #[must_use]
    pub const fn selected_block(&self) -> BlockStateId {
        let idx = self.selected_slot as usize;
        if idx < HOTBAR_SIZE {
            self.hotbar[idx]
        } else {
            self.hotbar[0]
        }
    }

    /// Selects a hotbar slot if `slot < HOTBAR_SIZE`, returning `true` if updated.
    pub fn select_slot(&mut self, slot: u8) -> bool {
        if usize::from(slot) < HOTBAR_SIZE {
            self.selected_slot = slot;
            true
        } else {
            false
        }
    }

    /// Replaces the block state in `slot` if `slot < HOTBAR_SIZE`, returning `true` if updated.
    pub fn set_hotbar_slot(&mut self, slot: usize, state: BlockStateId) -> bool {
        if slot < HOTBAR_SIZE {
            self.hotbar[slot] = state;
            true
        } else {
            false
        }
    }

    /// Updates `(yaw, pitch)` while sanitizing non-finite values and clamping pitch.
    pub fn set_look(&mut self, yaw: f64, pitch: f64) {
        if yaw.is_finite() {
            self.yaw = yaw;
        }
        if pitch.is_finite() {
            self.pitch = clamp_pitch(pitch);
        }
    }
}
