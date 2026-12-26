# Oak button — deep analysis

Block: `minecraft:oak_button`. **Absent entirely** from ZaCraftntion:
no states, no item, no recipe, no tile (grep for `button` in
`crates/` hits only mouse/UI buttons). This analysis covers the
whole button family where it matters, because oak is one of 14
near-identical blocks and the allocation decision is family-wide.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki cross-checked)

- **24 states**: `face` (floor/wall/ceiling) × `facing`
  (north/south/west/east) × `powered` (bool). Default
  wall/north/unpowered. Dump-identical in 26.1 (block 443, states
  10675–10698) and 1.21.11 (block 441).
- Hardness 0.5, blast 0.5, axe-fastest (`mineable/axe`) but **no
  harvest gate** — hand or any tool drops itself. Stack 64,
  `filterLight` 0, `emitLight` 0, no collision (`boundingBox:
  empty`), transparent. Map colour: planks-wood family
  [verify exact id — Wiki says only "Yes"]; note-block instrument
  **harp** (wood); wood sound group + click on press/release.
- **Flammable**: wooden buttons burn (spread 5 [verify burn odds]);
  crimson/warped/stone/polished-blackstone do not. Catches fire
  from lava (Java: wooden yes, others no).
- **Fuel**: wooden button smelts 0.5 items = 100 ticks.
- **Recipe**: 1 oak planks → 1 oak button, shapeless, any grid
  slot (inventory 2×2 legal). Each species matches its own planks;
  stone/polished-blackstone buttons take 1 stone / 1 polished
  blackstone. Oak planks already exist in tree, so the recipe is
  landable the moment the item exists.
- **Generation**: oak buttons generate in trial chambers beside
  dispensers (structures absent here — named deferral).

### Placement and support (identity, part 1)

- Clicked face decides the form: top face → `floor`, side face →
  `wall` with `facing` = outward normal, underside → `ceiling`.
  On floor/ceiling, `facing` follows player yaw (4 rotations).
- Support must be a **sturdy full face** of a full opaque block
  (Wiki: "side, bottom and top of any full opaque block"; since
  1.13 not on pistons). Support moved/removed/destroyed → button
  pops and **drops as item**. Flowing water/lava into its cell
  removes it with drop (Java); a piston pushing it or into its
  cell destroys it with drop (push reaction destroy). Not
  waterloggable. Mobs cannot spawn on it.

### Press behaviour (identity, part 2 — the monostable pulse)

- Use (right-click) presses it: `powered=true` for **30 game
  ticks** (1.5 s, 15 redstone ticks) for wooden buttons, then it
  releases itself. Stone/polished-blackstone: 20 ticks. This
  self-timing pulse is the block's whole purpose; an inert or
  toggle (lever-clone) row would fake parity.
- Pressing an already-powered button does not extend the pulse
  [verify re-press while powered is a no-op in Java].
- **Projectile press (wooden only)**: an arrow or thrown trident
  whose collision box touches the button presses it and **holds
  it powered until the projectile despawns (~1 minute) or is
  picked up** — not merely 30 ticks. Skeleton/dispenser arrows
  count; mobs cannot press directly. A wind charge (player or
  breeze) presses any button for the normal pulse only, no hold.
  Stone buttons ignore projectiles entirely.
- Sneak + use places a block against the button instead of
  pressing (standard use-on-block bypass).

### Power semantics (identity, part 3)

While powered, exactly like a lever's profile:
- **Strongly powers only its attachment block** at 15 (that block
  then relays to adjacent components/wire).
- **Weakly powers adjacent redstone components** directly: dust
  beside/below reads 15, repeaters/comparators facing away read
  15, pistons/lamps/mechanisms adjacent (incl. above/below)
  activate — "powers the air it occupies" in Wiki wording.
- A solid block beside it (not the attachment) does **not** relay.
- On press and on release it sends redstone updates to all
  components adjacent to itself **and** adjacent to its
  attachment block, same tick in Java.

### Geometry

- Small box hugging the support face: roughly 6/16 wide × 4/16
  tall × 2/16 deep unpressed, sinking to 1/16 deep pressed
  [verify exact Mojang model extents per face/facing]. No
  collision; outline/selection box = the model box.
- **No dedicated texture**: vanilla model uses the species planks
  texture (oak button = `oak_planks`). Faithful clones confirm —
  no `*button*.png` in f32/f64 `textures/block/`. So zero new
  tiles: reuse the existing oak planks tile with cropped UVs.
  A stretched full-tile box is the lever/candle fake class.

### Family table (all 14, dump-verified 26.1)

| Block | Tool | Pulse | Projectile | Flammable | Recipe |
|---|---|---|---|---|---|
| oak/spruce/birch/jungle/acacia/cherry/dark_oak/pale_oak/mangrove/bamboo button (10) | axe | 30 t | arrow/trident hold, wind charge | yes | 1 matching planks |
| crimson/warped button (2) | axe | 30 t | arrow/trident hold, wind charge | **no** | 1 matching planks |
| stone button | pickaxe | 20 t | wind charge only | no | 1 stone |
| polished_blackstone_button | pickaxe | 20 t | wind charge only | no | 1 polished blackstone |

All 14: 24 states, 0.5/0.5, no harvest gate, self-drop, stack 64.
Family allocation: **336 states / 14 items / 0 new tiles**
(planks/stone/blackstone tiles reused, cropped UVs).

## 2. Current ZaCraftntion behaviour

- Nothing: no `zc:oak_button` state/item/recipe; creative
  inventory cannot offer it; `/give` cannot resolve it.
- The nearest template is the lever (states 54/55), and cloning
  it imports three known defects:
  1. **Power over-broad**: `source_powers_direction`
     (`crates/zc-behavior/src/redstone.rs:27`) returns true for
     `LEVER_ON` in **all six directions**, and
     `is_strongly_powered_solid` treats every adjacent conductor
     as strongly powered. A button cloned from this relays
     through every neighbouring solid, not just its attachment.
  2. **No orientation**: lever has 2 states, one centred
     8/16 box (`LEVER_EXTENTS`, physics twin in
     `crates/zc-physics/src/shapes.rs`), floats on any face.
     Button needs face×facing forms hugging the support.
  3. **Use dispatch is lever-hard-coded**: `try_place`
     (`crates/zc-sim/src/interaction.rs:80`) intercepts
     right-click only for `LEVER_OFF/ON`, before hotbar
     validation, with **no sneak-bypass**. There is no general
     use-on-block seam to hang "press" on.
- **Scheduled updates exist** (`BehaviorEngine::scheduled_update`,
  dedup queue in zc-sim) — the 30-tick self-release has a host:
  press schedules a release at +30, release flips `powered`
  off and notifies. But neighbour updates are schedule-only
  (delay-1) where Java is same-tick, so press/release circuit
  response would lag one tick (shared immediate-update seam).
- **No projectile engine**: no arrows/tridents/wind charges in
  zc-entities/zc-sim, so the wooden-button hold-press identity
  has no producer. Behaviour also cannot see entities.
- **No sturdy-face predicate**, no clicked-face form selection
  in placement (pistons/command blocks orient by look direction
  only), no support-pop for attached props (lever floats
  forever; piston pop destroys lootless — shared bug).
- Props schema can carry the row (hardness/blast/push
  Destroy/drop/spawn_surface false/flammability) but
  `instrument` field is absent project-wide, and there is no
  per-state attachment direction for the power profile.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Existence | 24 states, item, recipe | absent entirely | H |
| Pulse | press → 30 t powered → self-release | no press, no timer host wired to a button | H |
| Strong power | attachment block only | lever template: all 6 neighbours relay | H |
| Placement | clicked-face form + sturdy gate + yaw facing | look-direction only, no support gate | H |
| Support loss / piston / fluid | pop **with drop** | floats / lootless destroy (lever class) | M |
| Projectile hold | arrow/trident holds wooden button ~1 min | no projectiles at all | M |
| Sneak-place | sneak places against it | use intercept has no sneak-bypass | M |
| Geometry | 6×4×2 box hugging support, sinks pressed, planks tile cropped | centred stretched box (lever class) | M |
| Data | flammable 5, fuel 100, harp, map colour | schema ready except instrument; values unrecorded | L |
| Generation | trial chambers | no structures | L |

## 4. Plan (dependency order)

1. **Family descriptor first**: one `BUTTON_SPECIES` table
   (name, planks/stone source, pulse ticks 30/20, projectile
   class, flammable, tile) driving 14×24 = 336 appended states,
   14 items, 14 one-ingredient recipes (inventory-legal),
   props arms merged per clippy. Land the family in one wave —
   oak alone would strand the descriptor design. Item places
   `powered=false`; default state wall/north.
2. **Attachment-keyed power profile** (shared with lever fix):
   `source_powers_direction` learns the attachment direction
   from state (face+facing → support offset); strong only
   toward support, weak-direct to components stays. Pin with
   circuit tests: relay through attachment vs no relay through
   side block, dust below wall button reads 15, lamp above
   ceiling button fires. Do not ship a powered button before
   this — the lever defect must not be cloned.
3. **Press + pulse**: generalise the `try_place` lever intercept
   into use-on-block dispatch with sneak-bypass; press sets
   `powered`, schedules release at +30 (wooden) via existing
   scheduled queue, release clears it; both edges notify
   neighbours of button and attachment (delay-1 until the
   immediate-update seam lands — label the deviation). Re-press
   while powered: no-op [verify].
4. **Placement/support**: clicked-face form selection +
   sturdy-face predicate (shared wall-torch/ladder/lever wave),
   yaw facing on floor/ceiling, support pop with drop, piston
   destroy with drop, fluid wash with drop, not waterloggable,
   spawn_surface false.
5. **Geometry**: per face/facing/powered extents (pressed sinks
   1/16) in meshing + physics in lockstep, oak planks tile with
   cropped UVs (zero new tiles family-wide). Selection box =
   model box; no collision.
6. **Projectile hold** (when projectile engine lands): arrow/
   trident contact presses wooden buttons and holds until
   projectile removal; wind charge pulse-only; stone immune.
   Until then record as named deferral, not silent absence.
7. **Data polish**: flammability, fuel 100 (wooden), map
   colour, harp instrument once the field exists, click sounds
   once audio lands, trial-chamber generation with structures.

## 5. Owner questions

- Land all 14 buttons as one descriptor wave (336 states,
  recommended) or oak first as the proving slice?
- Bundle the attachment-keyed power fix with the lever
  correction in the same wave (recommended — one emission
  profile), or button-only now and lever later?
- `--` criteria: recommended held until press/pulse (30 t pin),
  attachment-only strong power, placement forms + support pop,
  and recipe land; projectile hold and trial-chamber generation
  as named deferrals. Stricter alternative: hold for projectile
  hold, since arrow-held buttons are a real circuit idiom.
- Inert registration now (registration-first rule) vs hold the
  family until steps 2–3 can land with it, so no fake toggle
  button ever ships?
