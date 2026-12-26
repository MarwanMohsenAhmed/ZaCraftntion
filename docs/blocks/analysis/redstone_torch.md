# Redstone Torch — deep analysis

Block: `minecraft:redstone_torch` (floor form; the wall form is the
separate block `minecraft:redstone_wall_torch`, BLOCK-LIST line 293,
not yet studied/implemented). ZaCraftntion states 52
(`zc:redstone_torch`, lit) / 53 (`zc:redstone_torch_off`), item
`zc:redstone_torch`, tile 30 (Faithful `redstone_torch`).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki for behaviour)

- **2 states**: `lit` bool. Default lit. Identical in 26.1 (block
  273, states 6885–6886) and 1.21.11 (block 272, states 6684–6685).
  The sibling `redstone_wall_torch` has 8 states (`facing` × `lit`)
  and is the form placed against a side face — one item, two blocks.
- Hardness 0.0, blast 0.0, instant-break with any tool or hand, no
  harvest gate, stack 64, drops itself, no collision
  (`boundingBox: empty`), transparent, `filterLight` 0,
  **emission 7 when lit, 0 when unlit**, push reaction destroy
  (piston pops it **with drop**), map colour NONE (0) [verify],
  wood sound [verify], note-block instrument bass drum [verify].
- **Recipe**: 1 redstone dust above 1 stick (shaped vertical) → 1
  redstone torch. Both ingredients exist in tree (`zc:redstone`,
  `zc:stick`). Also an ingredient for repeater/comparator/activator
  rail (all absent).
- **Placement**: top face of a sturdy full block → floor torch;
  side face → wall torch leaning away from the wall; underside
  refused. Support loss pops it with drop. Not waterloggable;
  flowing water washes it away with drop, lava destroys without.
  Can attach to non-conductors (glass, slabs, stairs, fences,
  hoppers) — such torches can never be deactivated, because the
  attachment block cannot be powered.
- **Power semantics (the identity — a NOT gate)**: lit torch
  **strongly powers only the block directly above it** (that block
  relays 15 to adjacent wire/components) and **weakly powers its
  other direct neighbours** (adjacent dust reads 15, adjacent
  piston/lamp fires, but a solid block beside/below it does NOT
  relay). It never powers its attachment block (below, for floor
  form). It deactivates while its attachment block is powered
  (strongly or weakly — wire on top of the attachment block counts),
  inverting 0→15 and 1–15→0.
- **Timing**: state change takes **2 game ticks** (1 redstone tick)
  after the attachment block changes; it does not respond to all
  2-tick pulses in Java. Neighbour updates otherwise propagate the
  same tick.
- **Burn-out**: forced off more than 8 times in 60 game ticks →
  deactivates, fizz sound (`block.redstone_torch.burnout`) + smoke,
  ignores state changes until fewer than 8 changes remain in the
  trailing 60 ticks; Java may or may not self-retry after 160 ticks
  depending on update chain. No limit on repeat burn-outs. This is
  what stops a torch clock (torch powering its own attachment
  through a block) from running forever at full speed.
- Lit torch emits redstone-dust particles. Explosion drops itself
  (decay 1/power later). No fuel, no compost, not flammable.

## 2. Current ZaCraftntion behaviour

- **Floor form only, 2 states** (52/53) via `prop()` in
  `crates/zc-registry/src/builtin.rs`: opacity 0, emission 7/0,
  Cutout, `NonFull`, no collision, hardness 0. Props arm
  (`zc:redstone_torch*` prefix) sets push Destroy,
  `spawn_surface = false`, drop `zc:redstone_torch`. Blast 0
  correct by default; map colour 0 correct by default; sound left
  at default `SoundGroup::Stone` (should be wood [verify]);
  instrument field absent project-wide.
- **Inverter works for the floor case**: `is_torch_inhibited`
  (`crates/zc-behavior/src/redstone.rs`) checks the block below —
  source powering up, powered wire, strongly or weakly powered
  solid — and `step_torch` flips 52↔53 and wakes the neighbourhood
  (excluding Down). Wire/lamp/piston/TNT consumers read it through
  `source_powers_direction` / `is_neighbor_powering`. Determinism
  test builds a torch inverter circuit
  (`crates/zc-behavior/tests/redstone_tests.rs`).
- **Power is over-broad (strong/weak conflated)**:
  `source_powers_direction` returns true for the lit torch in every
  direction except Down, and `is_strongly_powered_solid` treats
  *any* adjacent conductor as strongly powered. So a solid block
  beside the torch relays 15 onward, where Minecraft only weakly
  powers it (no relay). Only the block above should relay. Same
  defect class as the lever (all 6 directions); circuits relying on
  side-blocks not relaying (torch towers, compact NOT gates) will
  over-power.
- **Timing is 1 tick, not 2**: `REDSTONE_TICK_DELAY = 1` for all
  redstone (`crates/zc-behavior/src/lib.rs`), so the torch flips
  one game tick early and responds to 1-tick pulses Minecraft
  ignores. Every torch-clock period and repeater-less delay chain
  is half the vanilla length.
- **No burn-out**: nothing counts state changes; a self-powering
  torch clock oscillates forever at 2-tick period (1 on + 1 off)
  instead of burning out after >8 offs in 60 ticks. No fizz/smoke
  (no audio/particle systems anyway).
- **No wall form**: `redstone_wall_torch` absent entirely — no
  states, no clicked-face form selection in `try_place`
  (`crates/zc-sim/src/interaction.rs` special-cases lever toggle,
  command blocks, pistons, logs only). Placing against a wall side
  produces the upright floor box floating in the adjacent cell, and
  its inhibitor check still reads the block *below*, not the wall
  behind — wall-mounted NOT gates (the commonest form) are
  impossible. `schedule_torches_on_adjacent_conductors` likewise
  only wakes torches *above* a conductor.
- **No placement support gate / support pop**: floats anywhere
  (mid-air against leaves, undersides); removing the block below
  leaves it floating and still inverting whatever is now below.
  No wash-away; piston pop destroys without drop (shared
  torch/wire/lever bug).
- **No recipe**: item exists (`zc-items` block_item → state 52)
  but redstone+stick crafting is absent — survival obtainable only
  via creative/starter kit. Feedstock is ready, so this is XS.
- **Geometry/texture**: centred 2/16 × 10/16 box (`TORCH_EXTENTS`,
  shared with plain torch; physics targeting box duplicated in
  `zc-physics/src/shapes.rs`), one tile (30) on **all faces and
  both states** — the unlit state renders with the lit Faithful
  texture. Faithful `redstone_torch_off.png` exists in both f32/f64
  clones but is **not bundled** in either pack (only
  `redstone_torch.png`); no top/bottom tiles, texture stretched
  over the inset box (the known lever/candle fake class). No
  particles.
- Correct already: emission 7/0, hardness/blast 0, instant break,
  self-drop, push Destroy, no collision, filterLight 0,
  attachment-block exclusion (Down) for the floor form, weak-power
  inhibition via wire-topped attachment block.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/forms | floor 2 + wall 8 | floor 2 only | H |
| Strong power | block above only | every neighbour except below relays | H |
| Delay | 2 game ticks | 1 tick | H |
| Burn-out | >8 offs/60 ticks → latch off | never; clocks run forever | M |
| Placement | face-derived form + sturdy gate | any cell, floor form | H |
| Support loss | pop with drop | floats forever | M |
| Recipe | redstone + stick | missing (feedstock ready) | M |
| Unlit texture | `redstone_torch_off` | lit texture both states | M |
| Piston/water | destroy with drop / wash with drop | destroy lootless / dams | M |
| Geometry | stick + head, wall lean | centred box, one tile stretched | L |
| Sound/map/instrument | wood / NONE / bass [verify] | Stone default / 0 ✓ / absent | L |
| Particles | dust particles lit, smoke on burn-out | none | L |

## 4. Plan (dependency order)

1. **XS data**: recipe 1 `zc:redstone` + 1 `zc:stick` → 1
   `zc:redstone_torch` (shapeless-count deviation labelled, shaped
   vertical when grid lands); bundle Faithful
   `redstone_torch_off` into both packs, allocate tile, split
   `tile_for_face` lit/unlit; sound arm Wood [verify]. Owner:
   `zc-items`, `zc-meshing`, `zc-render` assets.
2. **Strong/weak split in `zc-behavior`**: replace boolean
   `source_powers_direction` with a per-direction strength
   (None/Weak/Strong) — torch: Strong up, Weak sides, None down;
   lever: Strong attachment, Weak else; redstone block: Weak all
   [verify]. `is_strongly_powered_solid` only via Strong;
   wire/component reads accept Weak. Pin tests: side block does not
   relay, top block relays, attachment never powered. This is the
   shared fix the lever analysis also needs — do once.
3. **Per-block delay**: torch (and later repeater) schedule delay
   2 while wire stays 1; `update_delay` keyed by state family.
   Pin: attachment flip at t → torch flips at t+2; 1-tick pulse
   ignored.
4. **Wall form**: allocate 8 states (facing × lit) append-only,
   clicked-face placement in `zc-sim` (side face → wall form
   facing outward, underside refused), inhibitor reads attachment
   block behind, power profile rotates (Strong above still, None
   toward attachment), wake-up scan covers torches attached to any
   face of a conductor, lean geometry in mesher + physics shape.
   Needs sturdy-face predicate (shared with lever/torch/ladder).
5. **Support gate + pop**: placement requires sturdy support;
   neighbour update pops with drop on support loss (immediate
   seam), wash-away with drop, piston pop with drop (shared fix).
6. **Burn-out**: per-torch change history (needs somewhere to live:
   BE-lite or behaviour-side map keyed by pos — owner decision,
   interacts with save/replay determinism); >8 offs in trailing
   60 ticks → latch unlit, ignore changes until count <8, then
   re-evaluate on next update; fizz/smoke when audio/particles
   land. Pin torch-clock burn-out and recovery.
7. **Geometry**: multi-box stick+head with cropped UVs (shared
   custom-model system), top/bottom tiles.

`--` held until wall form + strong/weak + 2-tick delay land at
minimum; burn-out and support pop are identity-adjacent (clocks,
floating torches) and should not be waived silently.

## 5. Owner questions

- Burn-out history storage: BE-lite vs behaviour-side map, and does
  it persist in save/replay? (Java keeps it in a static per-world
  list, not in the block.)
- Land wall form in the same wave as plain `wall_torch` /
  `soul_wall_torch` / `copper_wall_torch` (shared attachment
  machinery), or redstone first since circuits need it?
- `--` criteria: is burn-out required, or is it deferrable like
  particles?
