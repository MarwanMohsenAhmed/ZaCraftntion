# ZaCraftntion

A clean Rust voxel engine: a Minecraft-style playable world with correct
sky/block lighting, chunk meshing, a `wgpu` renderer, deterministic
simulation, and a native Replay Studio.

This repository is a fresh start. The earlier TypeScript implementation was a
theory and feature proof; it is archived separately and is used only as a
behaviour reference. Nothing from it is copied here by default.

## How this engine is built

The engine is **not** built as one large project in one pass. It is built
library by library, and each library is finished, tested, and documented
before the next one starts. A large library is split into stages, and each
stage has its own acceptance gate.

Every finished library ships a complete guide in `docs/guides/` describing
its architecture, public API, function signatures, inputs, outputs, errors,
invariants, memory layout, and limits. Later work receives the guides of the
libraries it depends on instead of the full source tree, so each new stage
starts from a precise contract rather than from re-reading everything.

See `docs/ARCHITECTURE.md` for the crate map and build order, and
`docs/guides/README.md` for the guide format every library must follow.

## Build order

1. `zc-registry` + `zc-world` — block definitions and world storage (R0, current)
2. `zc-lighting` — incremental sky/block light propagation
3. `zc-terrain` — seeded procedural generation
4. `zc-meshing` — CPU section meshing with AO and light data
5. `zc-render` — `wgpu` renderer (Direct3D 12 / Vulkan / Metal / WebGPU)
6. `zc-physics` + `zc-sim` — AABB collision, player movement, 20 TPS tick
7. `zc-behavior` — fluids, redstone, falling blocks, TNT
8. `zc-entities` — mobs, AI, combat, drops, XP
9. `zc-replay` + `zc-save` — `.zcrep` recording/reconstruction, persistence
10. `zc-game` — window, input, UI, editor, Replay Studio (composition root)

## Design rules

- The world data is the truth. The renderer never owns game state.
- Core libraries have no window, GPU, DOM, or OS dependencies and stay
  portable to native and WebAssembly.
- Numeric IDs instead of object references; one owner for world data;
  parallel work receives owned snapshots and returns owned results.
- Simulation is deterministic: iteration order never changes results.
- Weak hardware first: design and measure for a Ryzen 5 3400G with integrated
  Vega graphics and 16 GB of shared-memory RAM.
- Original procedural assets only. No Mojang textures, fonts, sounds, or logo.

## License

MIT. See `LICENSE`.
