//! Deterministic Minecraft-style sky and block lighting for the `ZaCraftntion` engine.
//!
//! `zc-lighting` owns the propagation and removal algorithms for two independent
//! `0..=15` light channels (sky light and block light) stored in [`zc_world::World`].
//! It depends only on `zc-registry` and `zc-world`, uses zero external crates,
//! forbids `unsafe`, and compiles cleanly for both native and `wasm32` targets.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod engine;
mod stats;
mod transfer;

pub use engine::LightEngine;
pub use stats::LightStats;
