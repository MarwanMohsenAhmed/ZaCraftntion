//! Deterministic Minecraft-style sky and block lighting for the `ZaCraftntion` engine.
//!
//! `zc-lighting` owns the propagation and removal algorithms for two independent
//! `0..=15` light channels (sky light and block light) stored in [`zc_world::World`].
//! It depends only on `zc-registry` and `zc-world`, uses zero external crates,
//! forbids `unsafe`, and compiles cleanly for both native and `wasm32` targets.
//!
//! # Example
//!
//! ```
//! use zc_lighting::LightEngine;
//! use zc_registry::{builtin, Registry};
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};
//!
//! let registry = Registry::builtin();
//! let mut world = World::new();
//! let cpos = ChunkPos::new(0, 0);
//! world.insert_chunk(cpos, ChunkColumn::new());
//!
//! let mut lighting = LightEngine::new();
//! lighting.relight_chunk(&mut world, &registry, cpos);
//!
//! let pos = BlockPos::new(8, 20, 8);
//! let old = world.set_block(pos, builtin::TORCH, &registry).unwrap();
//! let stats = lighting.on_block_changed(&mut world, &registry, pos, old, builtin::TORCH);
//! assert_eq!(world.get_block_light(pos), 14);
//! assert!(stats.block_cells_changed > 0);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod engine;
mod stats;
mod transfer;

pub use engine::LightEngine;
pub use stats::LightStats;
