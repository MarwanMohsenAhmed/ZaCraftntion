# sponge — deep analysis and exact-parity plan

Status: studied; dry/wet rows landed inert (states 594/595), absorption
not implemented. Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Sponge" (read
2026-12-25), `docs/blocks/analysis/water.md`, and the current
ZaCraftntion code cited inline. One constants conflict in the sources
is flagged in §1.3 and must be settled before coding the cap.

## 0. Verdict in one paragraph

The static row is already exact — 0.6/0.6, hoe-fastest but hand drops
itself, opaque, map 18 COLOR_YELLOW for both forms, dedicated
`sponge` sound type, Faithful tiles 131/132, stack-64 items — and the
block does nothing: no absorption, no dry→wet conversion, no furnace
drying, no Nether drying, no drip particles, no survival source. The
missing piece is one instant (same-tick, unscheduled) breadth-first
search in `zc-behavior`: from the sponge, traverse only through
adjacent water-bearing cells, remove water (source and flowing alike,
plus the water inside waterlogged blocks, which survive drained),
stop at the depth boundary or the removal cap, and convert to wet
sponge iff at least one cell was drained. The one real architecture
gap is that our behavior engine has no immediate neighbor-update hook
— `neighbor_changed` only returns schedule requests — so absorption
needs a new immediate-outcome entry point the composition root calls
after every edit batch, not a 1-tick scheduled step (observable: water
would flow, and the sponge would sit dry for a tick, where Minecraft
absorbs in the placement update itself).

## 1. Minecraft spec

### 1.1 Identity and static properties

Two blocks, one item each, no block-state properties on either
(data dump: `sponge` id 99 / state 560, `wet_sponge` id 100 / state
561, identical in 26.1 and 1.21.11):

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 0.6 / 0.6, both forms | dump + Wiki |
| Tool | `mineable/hoe`; hand/any tool drops itself, hoe fastest (hand 0.9 s, wooden hoe 0.45 s) | dump + Wiki |
| Transparent / light | opaque, `filterLight` 15, emission 0 | dump |
| Collision / shape | full cube | dump |
| Map colour | 18 COLOR_YELLOW — the Wiki infobox is shared by both forms, so wet is also 18 (resolves our `[verify wet]` comment) | Wiki |
| Sound | dedicated `sponge` sound type (break/place vol 1.0 pitch 0.8; wet has its own set since 1.20.2), plus `block.sponge.absorb` on absorption | Wiki |
| Flammable / catches from lava | no / no | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Stack | 64 | dump |
| Renewable | no; no crafting recipe | Wiki |

### 1.2 Obtaining (survival source chain)

- Ocean monument "sponge rooms": wet sponges, average ~30 per room
  when the room generates; smaller clumps elsewhere in the monument.
- Elder guardian drops exactly 1 wet sponge (100%, Looting does not
  increase it).
- Nothing else. Dry sponge is never found naturally — every survival
  sponge starts wet and is dried by the player (§1.4).

### 1.3 Absorption — the core mechanic

Trigger and timing:

- Absorption is **instant and event-driven**, not ticked: it runs in
  the placement update (`onPlace`) and again on every neighbor update
  of the dry sponge (water placed/flowed/pistoned into contact later
  triggers it then). There is no delay, cooldown, or random tick.
- Item-form sponges never absorb. A wet sponge never absorbs.
- Conversion to `wet_sponge` happens **iff at least one water cell
  was actually removed**; a dry sponge placed with no reachable water
  stays dry indefinitely and remains armed for a later contact.
- Successful absorption plays `block.sponge.absorb` (volume/pitch
  reported as 0.8/1.0 on the Wiki sound table, 1.0/1.0 in one
  decompiled-code audit — `[verify]`).

Search shape (breadth-first, connectivity-bound):

- BFS seeded at the sponge cell, expanding through the 6 face
  neighbours. **Traversal propagates only through water-bearing
  cells** — air, solid blocks, and lava all stop that branch; the
  search never jumps a gap, so a sealed pocket one block behind a
  wall is untouched even well inside the radius.
- Eligible cells are anything whose fluid is water:
  - water source and **flowing water at every level** (a sponge
    touching only a stream still absorbs, and flowing cells are
    traversal nodes, not barriers);
  - **waterlogged blocks** — the water is drained and the block
    survives in its `waterlogged=false` state (slabs, stairs,
    fences, chests, leaves, mangrove roots, …); the drained cell
    still counts for traversal and toward the cap;
  - water plants / bubble columns (kelp, seagrass, tall seagrass)
    are removed outright as water-bearing cells `[verify exact
    per-block outcome: bucket-pickup semantics]`.
- Lava is never absorbed and never traversed.
- Removed water becomes air. Water outside the search then flows
  back in under normal fluid rules — absorption is a one-shot edit,
  not a persistent exclusion zone (the classic 9×9 pool refills
  around the wet sponge).

Bounds — **source conflict, settle before coding**:

- The long-standing description (older Wiki, Water article, and a
  controlled JE 1.20.1 room test) is: taxicab distance **7** from
  the sponge, at most **65** water blocks removed, nearest first.
  The room test is decisive for the cap: a 9×9 one-deep source pool
  (80 water cells around the placed sponge) had exactly 65 removed
  and 15 left. A cap of 118 cannot produce that result.
- The current Wiki Sponge page instead says "up to 6 blocks away",
  "octahedron vertices 4 units away", and "not more than 118
  blocks" — three numbers that are mutually inconsistent (a
  taxicab-6 octahedron has vertices at 6, and neither 6 nor 4
  yields 118 as a volume), so that sentence is corrupted or
  mid-edit and must not be implemented as written.
- Reconciliation that fits the decompiled shape
  (`removeWaterBreadthFirstSearch`, depth-six boundary): the BFS
  stores depth per queued cell starting at 0 on the sponge, expands
  cells with depth ≤ 6, and therefore *removes* water out to
  taxicab distance 7; the removal counter returns after the 65th
  removal (`++removed > 64`). Plan constants:
  `MAX_EXPAND_DEPTH = 6`, `MAX_REMOVED = 65`, both `[verify]`
  against a Mojang/decompiled pull for the target version before
  the implementation commit — the analysis deliberately does not
  bake in 118/6/4.
- Because the cap binds before the radius in open water, **visit
  order is observable**: BFS layer order (nearest first), and
  within a layer the queue order from the direction iteration
  order. Java `Direction` order is DOWN, UP, NORTH, SOUTH, WEST,
  EAST — not our `NEIGHBOR_ORDER` (Up, Down, South, North, East,
  West). Which 65 cells vanish in a flooded room depends on this;
  exact parity needs the Java order inside the sponge BFS
  `[verify direction order in current code]`. Duplicate queue
  entries for the same cell (reached from two parents) must not
  double-count: the cell is air/drained by the second visit, so
  the eligibility re-check at pop time handles it — do not add a
  visited set that changes order semantics without checking.

### 1.4 Wet sponge and drying

- Wet sponge: inert block, drips water particles, same static row.
- **Furnace**: smelting wet sponge → dry sponge, 0.15 XP. If an
  empty bucket sits in the fuel slot when drying completes, the
  water drains into it, leaving a water bucket there (the classic
  free-smelt loop: water bucket as fuel returns as water bucket).
  This needs furnace + item-remainder/bucket systems; neither
  exists yet.
- **Nether**: placing a wet sponge in an evaporating dimension
  dries it instantly with a steam puff. Needs dimensions.
- Bedrock-only dry-biome drying (overworld desert etc.) is **not**
  Java behaviour — do not implement.

## 2. Current ZaCraftntion behaviour

Landed in `b76b52d` (wave 17–19), verified in tree at `30b2241`:

- Registry: `SPONGE = 594`, `WET_SPONGE = 595`
  (`crates/zc-registry/src/builtin.rs:130`), both
  `opaque_cube(..., 0.6, ToolTag::Hoe)`, props arm blast 0.6,
  map 18, `SoundGroup::Sponge`. Static parity is complete except
  the stale `[verify wet]` comment (wet is 18, §1.1) and the
  unmodelled harp instrument (no instrument field anywhere yet).
- Meshing/render: tiles 131/132, Faithful 32x+64x bundled,
  `pack.toml` rows present. No drip particles (no particle system).
- Items: `block_item` rows for both forms; mining drops self by
  hand (no `requires_correct_tool`), hoe speed via tool tag.
- Behaviour: **none**. `update_delay`/`update_priority`/
  `scheduled_update` in `crates/zc-behavior/src/lib.rs` have no
  sponge arm; `neighbor_changed` returns only `ScheduleRequest`s.
  Placing a dry sponge in water leaves it dry forever; water flows
  around it as around any opaque cube.
- Waterlogging substrate: only dormant state axes exist — leaves
  `w1` variants (all species, `leaves_props/leaves_state`) and
  `MANGROVE_ROOTS_WATERLOGGED = 309`. There is no generic
  "drained state" mapping and no waterlogging mechanics
  (placement into source, contained flow) yet.
- Fluids: water source 12 + flowing 25–31, `fluid_kind`/
  `fluid_level` helpers exist; fluid step recomputes levels and
  spreads on a 5-tick delay, so post-absorption refill works if
  the affected neighbours are woken.
- No furnace/smelting, no buckets, no dimensions, no ocean
  monument, no elder guardian: the whole obtain/dry loop is
  creative/`/give`-only today.

## 3. Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | No absorption at all (dry sponge inert in water) | **Blocker** | The block's only function |
| 2 | No immediate neighbor-update hook in `zc-behavior` | **Blocker (arch.)** | `neighbor_changed` is schedule-only; absorption must not be a delayed scheduled step |
| 3 | Cap/radius constants conflict in sources (65/7 vs 118/6/4) | High | §1.3; verify against decompiled target version before coding |
| 4 | No generic drained-state mapping for waterlogged cells | Medium | Leaves `w1` + roots 309 today; every future waterloggable family needs one registry entry |
| 5 | BFS direction order vs Java `Direction` order | Medium | Observable only when cap binds; cheap to match inside sponge module |
| 6 | Post-absorption wakeups (refill, support pops) | Medium | Removed cells' fluid/gravity neighbours must be scheduled or the cavity stays frozen |
| 7 | Furnace drying + bucket-in-fuel-slot refill | Medium | Blocked on furnace/bucket systems, not sponge-specific |
| 8 | Nether instant drying | Low | Blocked on dimensions |
| 9 | Survival source (monument rooms, elder guardian) | Medium | Blocked on structures/mobs; creative-first is fine |
| 10 | Wet drip particles, absorb sound | Low | No particle/audio consumers yet; data (`SoundGroup::Sponge`) landed |
| 11 | Kelp/seagrass/bubble-column absorption outcomes | Low | Blocks absent; eligibility rule must be fluid-based so they slot in |

## 4. Implementation plan (dependency order)

1. **Settle constants** (owner/Mojang pull, §6 Q1): confirm
   expand-depth 6 / removal cap 65 / direction order against the
   target version's decompiled `SpongeBlock`. Everything below is
   written against those values.
2. **Registry drained-state mapping** (`zc-registry`): 
   `drained_state(id) -> Option<BlockStateId>` — leaves `w1 → w0`
   preserving species/distance/persistent via
   `leaves_props/leaves_state`, `309 → 308`; future waterloggable
   families (slab/stairs/fence/pane/…) add their row when they
   land. Also `is_water_bearing(id)` = water fluid states ∪
   drained-state sources. No new states, no id changes.
3. **Immediate-update hook** (`zc-behavior`): new
   `BehaviorEngine::immediate_neighbor_update(world, registry, pos)
   -> BehaviorOutcome` (name owner-chosen) that runs same-tick
   reactions for the edited cell and its 6 neighbours — sponge
   absorption first consumer. Composition root (viewer today,
   `zc-game` later) calls it after every edit batch: player
   place/break, command setblock/fill, piston moves, fluid edits
   that bring water into contact. This is the general
   `onPlace`/`neighborChanged` seam other blocks will need
   (concrete powder hydration is the same shape); do not special-
   case it inside the viewer. Guard re-entrancy: absorption edits
   (≤66) must not recursively re-trigger absorption for the same
   sponge — it is wet by then, and neighbouring dry sponges
   triggered by the cavity are correct Minecraft behaviour only
   via their own neighbor update, so one bounded pass over
   edited-cell + neighbours, no recursion into outcome edits.
4. **Sponge BFS** (`crates/zc-behavior/src/sponge.rs`):
   queue of `(BlockPos, depth)`, seed `(sponge, 0)`; pop, expand
   6 neighbours in Java direction order while `depth ≤ 6`;
   neighbour eligible iff `fluid_kind == Water` (→ air) or
   `drained_state` exists (→ drained state); commit via
   `commit_edit`, enqueue `(neighbour, depth+1)`, count removals,
   stop after 65. Skip unloaded/out-of-bounds cells (no traversal
   through them). If count > 0, convert sponge cell to
   `WET_SPONGE` as the final edit. Deterministic, allocation
   bounded (queue ≤ a few hundred entries; reuse a small Vec as
   ring buffer if profiling cares — it will not at 65 removals).
5. **Wakeups**: for every removed/drained cell, schedule eligible
   neighbours (fluids refill, gravity support loss, leaves
   distance) through the existing `schedule_eligible_neighbors`
   dedup path; add `MAX_SPONGE_EDITS = 66` beside the other
   outcome-bound constants and fix the `MAX_EDITS_PER_UPDATE` doc
   scope. Sound/particle emission rides the future audio/particle
   channel — record `block.sponge.absorb` as data, emit nothing.
6. **Tests** (exact, in `zc-behavior` tests):
   - single adjacent source → removed, sponge wet, same call;
   - flowing-only contact absorbs and traverses through flow;
   - air/solid/lava gap blocks traversal (sealed pocket intact);
   - straight water line: exactly 7 cells removed, 8th remains;
   - flooded room: exactly 65 removed, nearest-first shape pinned
     (this is the direction-order assertion);
   - no reachable water → stays dry, zero edits; later water
     contact via immediate update absorbs;
   - waterlogged leaves `w1` and roots 309 drain to `w0`/308 and
     traversal continues through them; count includes them;
   - wet sponge in water: zero edits;
   - refill: after absorption, scheduled fluid neighbours flow
     back (integration with fluid step);
   - chunk-border sponge does not traverse into unloaded chunks.
7. **Deferred consumers, recorded not faked**: furnace drying
   (with bucket refill) when furnace+buckets land; Nether drying
   with dimensions; monument/elder-guardian source with
   structures/mobs; drip particles with particle system. No inert
   recipe/item placeholders in the meantime.

## 5. Architecture notes

- No redesign needed beyond the immediate-update seam (step 3),
  which is a general missing piece, not sponge-specific debt.
  Scheduling absorption with delay 0/1 instead would be a visible
  parity break and is explicitly rejected.
- Eligibility must key on fluid identity + drained-state mapping,
  never on block-name prefixes — kelp/seagrass/bubble column and
  every waterloggable family then work by construction.
- `BehaviorOutcome.edits` is already an unbounded `Vec`; the 66-edit
  worst case needs no outcome-shape change, only the documented
  bound constant.
- Save/replay: absorption is deterministic given edit order; the
  immediate hook must be called from replayed edit application too,
  or replays diverge — put the call in the shared edit-application
  path, not only in viewer input handling.

## 6. Owner questions

1. Constants: accept expand-depth 6 / cap 65 / Java direction
   order from the room test + decompiled-shape reconciliation, or
   hold implementation for a Mojang/decompiled pull first?
   (Recommended: pull first — it is one method; the Wiki sentence
   is demonstrably corrupted.)
2. Immediate-update seam naming/scope: sponge-only entry point
   now, or the general `onPlace`/`neighborChanged` hook other
   blocks (concrete powder, coral death) will share?
   (Recommended: general seam, sponge first consumer.)
3. `--` criteria: absorption + tests with furnace/Nether/source
   as recorded deferrals, or hold `--` until the dry/wet loop is
   closable in survival? (Recommended: `--` on absorption;
   drying/source are other systems' waves.)
