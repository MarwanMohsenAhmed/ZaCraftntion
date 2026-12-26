//! Collision, swept AABB movement, voxel raycast, medium queries, and movement
//! constants for `ZaCraftntion`.
//!
//! All coordinates, extents, velocities, and distances use IEEE-754 `f64` in
//! Y-up right-handed world space (1 unit = 1 block, time in seconds).
//!
//! # Example
//!
//! ```
//! use zc_physics::{
//!     Aabb, Vec3, move_and_collide, raycast,
//!     constants::{DEFAULT_TICK_DT, GRAVITY, JUMP_VELOCITY, TERMINAL_VELOCITY, integrate_vertical_step},
//! };
//! use zc_registry::{Registry, builtin};
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World};
//!
//! let registry = Registry::builtin();
//! let mut world = World::new();
//! world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
//! world.set_block(BlockPos::new(2, 0, 2), builtin::STONE, &registry).unwrap();
//!
//! let player = Aabb::from_player_feet(Vec3::new(2.5, 1.0, 2.5));
//! let (dy, _vy) = integrate_vertical_step(JUMP_VELOCITY, GRAVITY, TERMINAL_VELOCITY, DEFAULT_TICK_DT);
//! let res = move_and_collide(&world, &registry, player, Vec3::new(0.0, dy, 0.0));
//! assert!(!res.on_ground);
//! assert!(res.aabb.feet_center().y > 1.0);
//!
//! let hit = raycast(&world, &registry, Vec3::new(2.5, 2.5, 2.5), Vec3::new(0.0, -1.0, 0.0), 5.0)
//!     .expect("ray hits stone top face");
//! assert_eq!(hit.block_pos, BlockPos::new(2, 0, 2));
//! assert_eq!(hit.face, Direction::Up);
//! ```

#![forbid(unsafe_code)]

pub mod collision;
pub mod constants;
pub mod math;
pub mod medium;
pub mod raycast;
pub mod shapes;

pub use collision::{
    is_aabb_free, move_and_collide, would_block_overlap_aabb, AxisContacts, MoveResult,
};
pub use constants::{fluid_constants, integrate_vertical_step, FluidConstants};
pub use math::{Aabb, Vec3, CONTACT_EPS, GROUND_PROBE_EPS};
pub use medium::{
    query_aabb_medium, query_block_contact, query_point_medium, BlockContact, Medium, MediumOverlap,
};
pub use raycast::{raycast, RaycastHit};
pub use shapes::{
    block_collision_aabb, block_collision_boxes, block_targeting_boxes, collision_shape,
    is_targetable, targeting_shape,
};
