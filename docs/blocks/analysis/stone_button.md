# Stone Button — deep analysis

Block: `minecraft:stone_button`. Absent entirely from ZaCraftntion: no
states, no item, no recipe, no tile arm (grep finds only mouse/UI
"button"). It is the monostable member of the face-attached input
family (lever = bistable, button = timed pulse), so it must land on
the same attachment/power machinery as the lever fix, not as a
lever clone with a timer glued on.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki cross-checked)

- **24 states**: `face` (floor/wall/ceiling) × `facing` (4) ×
  `powered` (bool). Dump: 26.1 block 275, states 6895–6918, default
  offset +9 = **wall/north/unpowered** (not floor — allocation must
  not assume a floor default). Identical shape in 1.21.11 (block
  274). Item 750, stack 64, drops itself.
- Hardness 0.5, blast 0.5, `mineable/pickaxe` **with harvest gate**
  (hand/wrong tool breaks it, drops nothing — unlike wooden
  buttons, which drop with any tool), transparent, filterLight 0,
  emitLight 0, no collision, map colour NONE (0), stone sound,
  instrument bass drum [verify], not flammable, push reaction
  destroy **with drop**, not waterloggable (flowing water/lava into
  its cell removes it with drop, Java).
- **Recipe**: 1 stone → 1 stone button (shapeless single
  ingredient; every button is 1 matching material → 1). `zc:stone`
  exists, so the recipe is landable the day the item exists — but
  note the survival chain gap: stone itself drops cobblestone and
  cobble→stone smelting does not exist yet, so survival feedstock
  is mined stone only until the furnace wave.
- **Placement**: clicked face decides form — top face → floor,
  side face → wall (facing = outward normal, i.e. opposite the
  player's look), underside → ceiling; floor/ceiling facing follows
  player yaw. Requires a sturdy support face (full opaque face in
  practice; cannot sit on a piston). Support moved/removed/
  destroyed → pops off with drop. Also generates in strongholds
  beside iron doors (structure generation absent project-wide).
- **Pulse (the identity)**: use while unpowered → `powered=true`
  immediately, scheduled tick **20 game ticks** (1 s; 10 redstone
  ticks) later → `powered=false`. Pressing again while powered
  does nothing and does **not** extend the pulse. Stone and
  polished blackstone: 20 ticks, player-only (plus wind charge).
  Wooden (12 variants): 30 ticks, also pressed by arrows/tridents
  stuck in it, held until the projectile despawns (~1 min) or is
  retrieved. **Arrows/tridents never press stone** — pinned
  negative, it is the reason stone buttons exist in traps.
- **Power semantics**: while powered it **strongly powers only its
  attachment block** at 15 (that block relays to adjacent wire/
  components), and **weakly powers adjacent components** directly
  (wire beside it reads 15, piston/lamp beside it fires, repeater/
  comparator facing away reads 15) — including through its own
  cell, so components on non-attachment sides still fire, but a
  solid block on a non-attachment side does **not** relay. State
  change sends neighbour updates to components adjacent to the
  button **and** adjacent to the attachment block, same tick.
- **Geometry**: outline box 6/16 wide × 4/16 tall × 2/16 deep
  unpressed, depth 1/16 pressed, hugging the attachment face;
  floor/ceiling forms swap the 6/4 axes with facing. No collision.
  Model texture is the plain `stone` texture with cropped UVs —
  there is no `stone_button.png` in Faithful f32/f64 (verified:
  zero `*button*` textures; the material tile is reused). Our
  bundled stone tile (id 1) already exists in both packs, so this
  block needs **0 new tiles**; what it needs is UV cropping, or
  the full stone texture gets stretched onto a 6×4 face (the
  lever/torch fake class).

## 2. Current ZaCraftntion behaviour

- Nothing: no registry row, item, recipe, meshing/physics extents,
  or behaviour arm. `is_redstone_source` knows only `LEVER_ON` and
  lit torch (`crates/zc-behavior/src/lib.rs`); the button cannot
  be placed, pressed, or even obtained in creative.
- The two seams it needs both exist in defective form:
  - **Use-on-block**: `try_place` (`crates/zc-sim/src/interaction.rs`)
    hard-codes the lever toggle before hotbar validation, with no
    sneak-bypass. A button press is the same shape (edit +
    neighbour wakeup) **plus a self-schedule**, and `ActionOutcome`
    carries only a `BlockEdit` — there is no channel for the press
    to enqueue its own 20-tick unpress except via
    `neighbor_changed` on the edited cell.
  - **Scheduling trap**: `neighbor_changed` asks
    `schedule_request_for(pos, state)` for the edited cell, and
    `update_delay` returns `REDSTONE_TICK_DELAY = 1` for redstone
    blocks. If buttons are naively added to `is_redstone_block`,
    every neighbour change near a pressed button reschedules it at
    delay 1 and the pulse collapses to ~1 tick; if delay is made
    20 unconditionally, neighbour wakeups keep pushing the unpress
    out (pulse extension Minecraft does not have). The unpress
    must be scheduled **once, at press time, delay 20**, and
    neighbour changes must never reschedule a button. That means
    button delay cannot ride the generic `update_delay` table —
    it needs a press-time explicit `ScheduleRequest` (sim →
    behaviour intent) or a powered-only delay arm plus queue dedup
    semantics checked against re-press/neighbour cases. Queue
    dedup is exact-match, so a delay-20 request and a later
    delay-1 request for the same cell would both fire.
  - **Power**: `source_powers_direction`
    (`crates/zc-behavior/src/redstone.rs`) is boolean and
    direction-only: `LEVER_ON`/`REDSTONE_BLOCK` power all 6
    directions, which is exactly the lever defect (relays through
    every neighbour solid). A powered button added the same way
    would strongly power all six neighbours — wrong in the same
    way, and it would cement the defect into a second family.
    Correct semantics need the emission-profile work: strong only
    toward the attachment direction (derived from face+facing),
    weak-direct to adjacent components. `is_strongly_powered_solid`
    and `compute_wire_power` both consume
    `source_powers_direction`, so one attachment-aware fix serves
    lever + button + pressure plate + tripwire hook.
- Placement context exists partially: `try_place` already derives
  log axis and piston/command facing from `hit.face`/look, so
  face→form mapping is a known pattern; but there is no
  sturdy-face predicate, no support gate, and no support pop
  (schedule-only `neighbor_changed` means a popped button would
  float until its own tick — and an unpowered button has no tick
  coming at all). Immediate neighbour-update seam is the shared
  blocker (sponge/door/rail class).
- Meshing/physics: `NonFull` extents are duplicated tables
  (`zc-meshing` `non_full_extents`, `zc-physics` `non_full_shape`)
  with a centred-box default; a button needs 12 orientation boxes
  × 2 depths in lockstep in both, plus cropped UVs the mesher
  cannot express yet (multi-box/UV-crop system shared with
  lever/torch/lantern/candle).

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Existence | 24 states + item + recipe | absent entirely | H |
| Pulse | 20 ticks, no extension on re-press | no press, no timer channel | H |
| Strong power | attachment block only | seam powers all 6 (lever defect) | H |
| Placement | face-derived form + sturdy gate | pattern exists, no predicate/gate | H |
| Support loss | pop with drop, same tick | floats (no immediate seam) | M |
| Recipe | 1 stone → 1 | ingredient exists, recipe absent | M |
| Harvest | pickaxe gate, else no drop | no row to gate | M |
| Geometry | 6×4×2 (1 pressed), cropped stone UV | centred-box default, stretched UV | M |
| Projectile negative | arrows never press stone | no projectiles at all yet | L |
| Sound/map/instrument | stone / NONE / bass [verify] | unset (no row) | L |

## 4. Plan (dependency order)

1. **Family descriptor first**: buttons are 14 blocks × 24 states
   = 336 states (stone, polished blackstone, 12 wooden). Land a
   `BUTTON_FAMILY` descriptor (material, press_ticks 20/30,
   projectile_pressable bool, tool/gate, tile) like
   `WOOD_SPECIES`/`LEAVES_SPECIES`, even if only stone is wired
   first — append-only ids make a stone-only ad-hoc layout a
   permanent wart. Allocation: 24 states / 1 item / 0 new tiles
   for stone; family 336 / 14 / 0 (all reuse material tiles).
2. **Rows + item + recipe**: NonFull, no collision, opacity 0,
   hardness/blast 0.5, pickaxe + requires-correct-tool, push
   Destroy, map 0, stone sound, drop self; recipe 1×`zc:stone`.
   Guard test: every powered state resolves props/drop.
3. **Attachment-aware power** (shared lever fix):
   `source_powers_direction` learns attachment direction from
   face+facing; strong only into support, weak-direct elsewhere.
   Pin with circuit tests: relay through attachment solid = yes,
   relay through side solid = no, wire beside button = 15,
   piston beside button fires.
4. **Press + timer**: use-on-block dispatch generalised from the
   lever hard-code (with sneak-bypass); press only if unpowered;
   explicit delay-20 self-schedule at press time, neighbour
   changes never reschedule buttons; unpress step flips powered
   off and wakes button + attachment neighbours. Pin: pulse
   exactly 20 ticks, re-press at tick 10 does not extend,
   neighbour edit at tick 10 does not shorten/extend.
5. **Placement + support**: clicked-face form + yaw facing,
   sturdy-face predicate (shared wall-torch/ladder/lever wave),
   support pop with drop on the immediate-update seam; water/lava
   wash-away with drop; piston destroy with drop (shared
   torch/wire lootless-pop bug).
6. **Geometry**: 12 orientation extents × pressed depth in
   meshing+physics lockstep, cropped stone UVs via the multi-box
   model system; interim single box labelled as the lever-class
   fake, not parity.
7. **Later consumers**: wind-charge press (breeze), wooden
   arrow/trident hold (projectile engine), stronghold generation,
   comparator/repeater readout (absent components).

## 5. Owner questions

- Land the full 14-button family in one descriptor wave (336
  states) or stone + polished blackstone first (48) with the
  descriptor shaped for the wooden twelve?
- Attachment-aware power fix bundled with the lever correction
  (recommended — same seam, same tests) or button-only first?
- `--` held until pulse timing + attachment power + placement/
  support pop land (recommended); geometry polish may trail, an
  inert or lever-clone button must not earn it.
