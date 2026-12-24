# R6b1 Design Note: Redstone Core in `zc-behavior`

## 1. Design Goals and Constraints

R6b1 extends `crates/zc-behavior` with a deterministic, zero-dependency v1 redstone power engine while preserving 100% compatibility with R6a fluid/falling behavior, `viewer.rs`, and the existing 27 integration tests (unchanged).

Key architectural constraints:
- **No `zc-sim` dependency**: `zc-behavior` stays a pure single-step rule engine returning `BehaviorOutcome { edits, schedule }`.
- **Unchanged `BehaviorConfig` layout (`32` bytes)** and unchanged `neighbor_changed(&self, world: &World, pos: BlockPos)` signature so existing callers (`viewer.rs`) and tests compile and pass without modification.
- **Strict determinism**: fixed `NEIGHBOR_ORDER` (`Direction::ALL`), no `HashMap`/`HashSet`, no floats, no wall clock, no `unsafe`, Rust edition 2021 syntax only.

## 2. Stateless Derived Power Queries vs. Stored Block States

In `zc-registry`, only wires (`REDSTONE_WIRE_0..=15`), torches (`REDSTONE_TORCH` / `REDSTONE_TORCH_OFF`), levers (`LEVER_OFF` / `LEVER_ON`), and lamps (`REDSTONE_LAMP` / `REDSTONE_LAMP_LIT`) have explicit block states. Solid conductors (`STONE`, `DIRT`, etc.) do **not** have powered/unpowered block states.

Therefore, strong power and weak power on solid conductors are **derived O(1) local queries** over a solid's 6 cardinal neighbors:
- `is_redstone_conductor(state, registry)`: opaque, full-cube, collidable blocks, **excluding** `REDSTONE_LAMP` and `REDSTONE_LAMP_LIT`. Excluding both lamp states (not just `REDSTONE_LAMP_LIT`) prevents a 1-tick transient pulse through an unlit lamp before it swaps to lit.
- `is_strongly_powered_solid(world, registry, pos)`: conductor adjacent to `LEVER_ON` (any direction) or lit `REDSTONE_TORCH` (any direction except directly above `pos`).
- `is_weakly_powered_solid(world, registry, pos)`: conductor adjacent to any wire with `power > 0`.

Because strong/weak power are derived from adjacent sources/wires, strong power never chains across two solids, and weak power never feeds wires or lamps through a solid — it is consulted **only** by `is_torch_inhibited` for a redstone torch sitting directly above that solid (`pos + Down`).

## 3. Exact Wire Power Formula and Convergence Proof

For a wire at `p`:
```text
compute_wire_power(p) = max over d in NEIGHBOR_ORDER of:
    15                        if (p + d) is a source powering p, or a strongly powered solid
    max(0, wire_power(p+d)-1) if (p + d) is a redstone wire
    0                         otherwise
```

**Why rings, T-junctions, and grids always converge:**
- Define the local update operator $F$ on wire power assignments $P \in \{0..15\}^V$.
- $F$ is monotone with respect to neighbor powers, and every wire-to-wire edge strictly contracts power by $-1$ ($\max(0, w - 1)$).
- When a source is turned ON, powers rise monotonically up to $\max(0, 15 - \text{dist}_{\text{source}})$ and stop changing.
- When a source is turned OFF on a closed ring or 2D grid, let $M(t) = \max_{v} P_v(t) > 0$. Every wire holding $M(t)$ sees neighbors of power at most $M(t)$, so its next power is at most $M(t) - 1$. Thus the global maximum strictly decreases by at least 1 per tick until $M = 0$, at which point no cell changes state and the queue empties.

## 4. Torch Feedback Oscillator Period Analysis

A redstone torch at `T` is inhibited iff `B = T + Down` is powered (wire `> 0`, source powering `T`, strongly powered solid, or weakly powered solid), and a lit torch powers all 6 cardinal neighbors **except** `B = T + Down`.

Can a single torch oscillate with a 2-tick full cycle (1 tick ON, 1 tick OFF)?
- No: because `T` does not power `B` directly and strong power does not chain across solids, any feedback path from `T` back to `B` must pass through at least one intermediate scheduled redstone component (e.g., wire `W`) with delay `1` tick.
- Furthermore, a pure torch-only cycle without wire is geometrically impossible in 3D because every edge `T2 -> B1` requires `y(T2) <= y(B1) = y(T1) - 1` (strictly decreasing `y`).
- The **minimal** feedback loop in v1 is `T(0,2,0) -> S(1,2,0) [strong, 0 tick] -> W(1,1,0) [1 tick] -> B(0,1,0) [weak, 0 tick] -> T(0,2,0) [1 tick]`.
- In this minimal loop, `T` toggles every **2 ticks** (2-tick half-period / pulse width; 4-tick full ON→OFF→ON cycle), with `<= 1` edit per update and queue length strictly bounded (`<= 4`).

## 5. Second-Hop Wakeup and Exact Per-Call Bounds

Because solid conductors have no scheduled update of their own, changing a source or wire beside a solid `S` must wake reactive redstone blocks on the other faces of `S`:
- **Wire change**: wakes direct reactive neighbors (`<= 6`) + redstone torches at `S + Up` for each adjacent conductor `S` (`<= 5`, since `S = pos + Down` yields `S + Up == pos`). Total `<= 11`.
- **Torch flip**: wakes direct reactive neighbors (`dir != Down`) and reactive neighbors of adjacent conductors (`dir != Down`). Since a cell at distance 1 is either a reactive block (1 cell) or a conductor (0 cells at distance 1, contributing axis-aligned `2*d` + shared diagonal distance-2 cells), the deduplicated total is at most `(5 - k) + k + 12 = 17` (and `<= 18` for a lever across all 6 directions: `(6 - k) + k + 12 = 18`).
- Therefore:
  - `MAX_EDITS_PER_UPDATE = 5` holds unchanged (redstone max = `1`).
  - `MAX_SCHEDULES_PER_UPDATE = 19` holds unchanged (fluid max = `19`, redstone max = `18`).
- **`neighbor_changed(&self, world, pos)`**: does not receive `&Registry` or `old_state`. To ensure breaking a lever/torch/wire beside a solid `S` (leaving `AIR` at `pos`) still wakes reactive redstone components on the other faces of `S`, `neighbor_changed` performs a deterministic deduplicated 2nd-hop scan through non-air, non-fluid, non-redstone cardinal neighbors for reactive redstone blocks (`wire`, `torch`, `lamp` — excluding `lever` so levers never cascade).
  - Worst-case bound: `1` (`pos`) + `6` (cardinal neighbors, e.g. `SAND`, which are both falling blocks and potential conductors) + `18` (all 18 distinct 3D lattice points at Manhattan distance 2) = **`25`**.
  - `MAX_SCHEDULES_PER_NEIGHBOR_CHANGE` is honestly extended from `7` to `25`.
