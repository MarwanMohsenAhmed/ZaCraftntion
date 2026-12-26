//! Movement integration for dry walk, fluid swim, and creative fly modes.

use crate::input::{horizontal_basis, InputFrame};
use crate::player::{MoveMode, PlayerState};
use crate::{COYOTE_TICKS, FLY_SPEED_MULTIPLIER, JUMP_BUFFER_TICKS, TICK_DT};
use zc_physics::constants::{
    fluid_constants, integrate_vertical_step, AIR_ACCELERATION, AIR_DRAG, GRAVITY,
    GROUND_ACCELERATION, GROUND_FRICTION, JUMP_VELOCITY, SNEAK_SPEED, SPRINT_SPEED,
    TERMINAL_VELOCITY, WALK_SPEED,
};
use zc_physics::{
    move_and_collide, query_aabb_medium, query_block_contact, query_point_medium, AxisContacts,
    Medium, Vec3,
};
use zc_registry::Registry;
use zc_world::World;

const VELOCITY_STOP_EPS: f64 = 1.0e-4;
const FLY_VERTICAL_MULTIPLIER: f64 = 1.75;
const LEDGE_EXIT_JUMP_SCALE: f64 = 0.75;

#[derive(Copy, Clone, Debug, Default)]
pub(crate) struct MovementTrackers {
    pub coyote_ticks: u8,
    pub jump_buffer_ticks: u8,
    pub prev_jump_held: bool,
    pub last_horizontal_contact: bool,
}

#[derive(Copy, Clone, Debug)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct MovementOutcome {
    pub contacts: AxisContacts,
    pub medium: Medium,
    pub eye_medium: Medium,
    pub jumped: bool,
    pub landed: bool,
    pub stepped_up: bool,
    pub hit_head: bool,
}

fn approach_scalar(current: f64, target: f64, max_delta: f64) -> f64 {
    let diff = target - current;
    if diff.abs() <= max_delta {
        target
    } else {
        current + diff.signum() * max_delta
    }
}

fn approach_xz(vx: f64, vz: f64, target_x: f64, target_z: f64, max_delta: f64) -> (f64, f64) {
    let dx = target_x - vx;
    let dz = target_z - vz;
    let dist_sq = dx * dx + dz * dz;
    if dist_sq <= max_delta * max_delta {
        (target_x, target_z)
    } else {
        let scale = max_delta / dist_sq.sqrt();
        (vx + dx * scale, vz + dz * scale)
    }
}

fn wish_direction_xz(yaw: f64, input: &InputFrame) -> (f64, f64, bool) {
    let f_axis = f64::from(i8::from(input.forward) - i8::from(input.back));
    let s_axis = f64::from(i8::from(input.right) - i8::from(input.left));
    if f_axis == 0.0 && s_axis == 0.0 {
        return (0.0, 0.0, false);
    }
    let (forward, right) = horizontal_basis(yaw);
    let wx = forward.x * f_axis + right.x * s_axis;
    let wz = forward.z * f_axis + right.z * s_axis;
    let len = (wx * wx + wz * wz).sqrt();
    if len <= 0.0 || !len.is_finite() {
        return (0.0, 0.0, false);
    }
    (wx / len, wz / len, true)
}

#[allow(clippy::too_many_lines)]
pub(crate) fn step_movement(
    world: &World,
    registry: &Registry,
    player: &mut PlayerState,
    trackers: &mut MovementTrackers,
    input: &InputFrame,
) -> MovementOutcome {
    if !player.velocity.x.is_finite() {
        player.velocity.x = 0.0;
    }
    if !player.velocity.y.is_finite() {
        player.velocity.y = 0.0;
    }
    if !player.velocity.z.is_finite() {
        player.velocity.z = 0.0;
    }
    if !player.feet.is_finite() {
        player.on_ground = false;
        trackers.coyote_ticks = 0;
        trackers.jump_buffer_ticks = 0;
        trackers.last_horizontal_contact = false;
        trackers.prev_jump_held = input.jump;
        return MovementOutcome {
            contacts: AxisContacts::default(),
            medium: Medium::Air,
            eye_medium: Medium::Air,
            jumped: false,
            landed: false,
            stepped_up: false,
            hit_head: false,
        };
    }

    let body_overlap = query_aabb_medium(world, registry, player.aabb());
    let eye_medium = query_point_medium(world, registry, player.eye_position());
    let dominant_medium = body_overlap.dominant();

    let jump_edge = input.jump && !trackers.prev_jump_held;
    let was_on_ground = player.on_ground;
    let mut jumped = false;

    if player.mode == MoveMode::Walk && !body_overlap.is_in_fluid() {
        if player.on_ground {
            trackers.coyote_ticks = COYOTE_TICKS;
        }
        if jump_edge {
            trackers.jump_buffer_ticks = JUMP_BUFFER_TICKS;
        }
    } else {
        trackers.coyote_ticks = 0;
        trackers.jump_buffer_ticks = 0;
    }

    let (wish_x, wish_z, has_wish) = wish_direction_xz(player.yaw, input);

    let delta = match player.mode {
        MoveMode::Fly => {
            let sprinting = input.sprint && input.forward && !input.back;
            let base_h = if sprinting { SPRINT_SPEED } else { WALK_SPEED };
            let target_h = base_h * FLY_SPEED_MULTIPLIER;
            let (vx, vz) = if has_wish {
                approach_xz(
                    player.velocity.x,
                    player.velocity.z,
                    wish_x * target_h,
                    wish_z * target_h,
                    GROUND_ACCELERATION * FLY_SPEED_MULTIPLIER * TICK_DT,
                )
            } else {
                let damp = (1.0 - GROUND_FRICTION * TICK_DT).max(0.0);
                let nx = player.velocity.x * damp;
                let nz = player.velocity.z * damp;
                if nx * nx + nz * nz < VELOCITY_STOP_EPS * VELOCITY_STOP_EPS {
                    (0.0, 0.0)
                } else {
                    (nx, nz)
                }
            };

            let v_axis = f64::from(i8::from(input.jump) - i8::from(input.sneak));
            let target_vy = v_axis * WALK_SPEED * FLY_VERTICAL_MULTIPLIER;
            let vy = if v_axis == 0.0 {
                let damp = (1.0 - GROUND_FRICTION * TICK_DT).max(0.0);
                let ny = player.velocity.y * damp;
                if ny.abs() < VELOCITY_STOP_EPS {
                    0.0
                } else {
                    ny
                }
            } else {
                approach_scalar(
                    player.velocity.y,
                    target_vy,
                    GROUND_ACCELERATION * FLY_VERTICAL_MULTIPLIER * TICK_DT,
                )
            };

            player.velocity = Vec3::new(vx, vy, vz);
            player.velocity.scale(TICK_DT)
        }
        MoveMode::Walk if body_overlap.is_in_fluid() => {
            let fluid =
                fluid_constants(dominant_medium).unwrap_or(zc_physics::constants::WATER_FLUID);
            let drag_factor = (1.0 - fluid.drag * TICK_DT).max(0.0);

            let mut vx = player.velocity.x * drag_factor;
            let mut vz = player.velocity.z * drag_factor;
            let max_h = if input.sneak {
                SNEAK_SPEED.min(fluid.max_speed)
            } else {
                fluid.max_speed
            };
            if has_wish {
                vx += wish_x * fluid.swim_thrust * TICK_DT;
                vz += wish_z * fluid.swim_thrust * TICK_DT;
                let h_speed = (vx * vx + vz * vz).sqrt();
                if h_speed > max_h {
                    let s = max_h / h_speed;
                    vx *= s;
                    vz *= s;
                }
            } else if vx * vx + vz * vz < VELOCITY_STOP_EPS * VELOCITY_STOP_EPS {
                vx = 0.0;
                vz = 0.0;
            }

            let eff_gravity = GRAVITY * fluid.gravity_scale;
            let mut vy = player.velocity.y * drag_factor;
            let mut ledge_boost = false;

            if input.jump {
                if eye_medium == Medium::Air && trackers.last_horizontal_contact {
                    vy = vy.max(JUMP_VELOCITY * LEDGE_EXIT_JUMP_SCALE);
                    ledge_boost = true;
                } else {
                    vy += fluid.swim_thrust * TICK_DT;
                }
            } else if input.sneak {
                vy -= fluid.swim_thrust * 0.5 * TICK_DT;
            }

            if !ledge_boost {
                vy = vy.clamp(-fluid.max_speed, fluid.max_speed);
            }

            let (dy, mut vy_next) =
                integrate_vertical_step(vy, eff_gravity, fluid.max_speed, TICK_DT);
            if !ledge_boost {
                vy_next = vy_next.clamp(-fluid.max_speed, fluid.max_speed);
            }

            player.velocity = Vec3::new(vx, vy_next, vz);
            Vec3::new(vx * TICK_DT, dy, vz * TICK_DT)
        }
        MoveMode::Walk => {
            let contact = query_block_contact(world, registry, player.aabb(), player.feet);
            let sprinting = input.sprint && input.forward && !input.back && !input.sneak;
            let base_speed = if input.sneak {
                SNEAK_SPEED
            } else if sprinting {
                SPRINT_SPEED
            } else {
                WALK_SPEED
            };
            let target_speed = base_speed * contact.speed_factor;
            let friction_scale = if contact.ground_friction > 0.601 {
                ((1.0 - contact.ground_friction) / 0.4).clamp(0.01, 1.0)
            } else {
                1.0
            };

            let (mut vx, mut vz) = if player.on_ground {
                if has_wish {
                    approach_xz(
                        player.velocity.x,
                        player.velocity.z,
                        wish_x * target_speed,
                        wish_z * target_speed,
                        GROUND_ACCELERATION * friction_scale * TICK_DT,
                    )
                } else {
                    let damp = (1.0 - GROUND_FRICTION * friction_scale * TICK_DT).max(0.0);
                    let nx = player.velocity.x * damp;
                    let nz = player.velocity.z * damp;
                    if nx * nx + nz * nz < VELOCITY_STOP_EPS * VELOCITY_STOP_EPS {
                        (0.0, 0.0)
                    } else {
                        (nx, nz)
                    }
                }
            } else {
                let damp = (1.0 - AIR_DRAG * TICK_DT).max(0.0);
                let ax = player.velocity.x * damp;
                let az = player.velocity.z * damp;
                if has_wish {
                    approach_xz(
                        ax,
                        az,
                        wish_x * target_speed,
                        wish_z * target_speed,
                        AIR_ACCELERATION * TICK_DT,
                    )
                } else if ax * ax + az * az < VELOCITY_STOP_EPS * VELOCITY_STOP_EPS {
                    (0.0, 0.0)
                } else {
                    (ax, az)
                }
            };

            let mut vy = player.velocity.y;
            if trackers.jump_buffer_ticks > 0 && trackers.coyote_ticks > 0 {
                vy = JUMP_VELOCITY * contact.jump_factor;
                player.on_ground = false;
                trackers.coyote_ticks = 0;
                trackers.jump_buffer_ticks = 0;
                jumped = true;
            } else {
                if !player.on_ground {
                    trackers.coyote_ticks = trackers.coyote_ticks.saturating_sub(1);
                }
                if !jump_edge {
                    trackers.jump_buffer_ticks = trackers.jump_buffer_ticks.saturating_sub(1);
                }
            }

            let (mut dy, mut vy_next) =
                integrate_vertical_step(vy, GRAVITY, TERMINAL_VELOCITY, TICK_DT);

            if contact.in_cobweb {
                vx *= 0.25;
                vz *= 0.25;
                vy_next *= 0.05;
                dy = vy_next * TICK_DT;
            } else if contact.in_powder_snow {
                vx *= 0.9;
                vz *= 0.9;
                if vy_next < -1.0 {
                    vy_next = -1.0;
                    dy = vy_next * TICK_DT;
                }
            } else if contact.beside_honey && !player.on_ground && vy_next < -1.0 {
                vy_next = -1.0;
                dy = vy_next * TICK_DT;
            }

            player.velocity = Vec3::new(vx, vy_next, vz);
            Vec3::new(vx * TICK_DT, dy, vz * TICK_DT)
        }
    };

    let moved = move_and_collide(world, registry, player.aabb(), delta);
    player.feet = moved.feet_center;

    if moved.contacts.pos_x || moved.contacts.neg_x {
        player.velocity.x = 0.0;
    }
    if moved.contacts.pos_z || moved.contacts.neg_z {
        player.velocity.z = 0.0;
    }
    let mut bounced_on_slime = false;
    if moved.contacts.neg_y && player.velocity.y < 0.0 {
        if player.mode == MoveMode::Walk && !input.sneak {
            let post_contact = query_block_contact(world, registry, moved.aabb, moved.feet_center);
            if post_contact.on_slime && player.velocity.y < -0.5 {
                player.velocity.y = -player.velocity.y;
                bounced_on_slime = true;
            } else {
                player.velocity.y = 0.0;
            }
        } else {
            player.velocity.y = 0.0;
        }
    }
    if moved.contacts.pos_y && player.velocity.y > 0.0 {
        player.velocity.y = 0.0;
    }

    player.on_ground = if player.mode == MoveMode::Fly || bounced_on_slime {
        false
    } else {
        moved.on_ground
    };

    let landed = !was_on_ground && player.on_ground;
    trackers.last_horizontal_contact = moved.contacts.any_horizontal();
    trackers.prev_jump_held = input.jump;

    MovementOutcome {
        contacts: moved.contacts,
        medium: dominant_medium,
        eye_medium,
        jumped,
        landed,
        stepped_up: moved.stepped_up,
        hit_head: moved.hit_head,
    }
}
