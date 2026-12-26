# Tripwire Hook — deep analysis

Block: `minecraft:tripwire_hook`. **Absent entirely** from
ZaCraftntion: no states, no item, no tile, no recipe, no string
circuit. Its sibling `minecraft:tripwire` (the string block) is
also absent and is a separate BLOCK-LIST entry; the hook cannot
be analysed honestly without it, because the hook's identity is
being one end of a two-hook string circuit, not a wall ornament.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11)

Identical row in both dumps (26.1 block 401, states 9583–9598;
1.21.11 block 400, states 9382–9397):

- **16 states**: `attached` (bool) × `facing` (north/south/west/
  east) × `powered` (bool). No up/down facing — wall-mounted
  only. Default state is unattached, unpowered.
- Hardness 0.0, blast resistance 0.0 (instant-break by hand, no
  tool accelerates or gates it [verify tool speed]), stack 64,
  drops itself, `filterLight` 0, no collision (`boundingBox:
  empty`), transparent, emission 0. Not waterloggable in Java
  (Bedrock clone trap). Map colour NONE (0) [verify], wood sound
  [verify], note-block instrument bass drum [verify].
- **Recipe**: iron ingot above stick above any planks, shaped
  vertical column → **2 hooks**. All three ingredients already
  exist as items in tree (`zc:iron_ingot`, stick, planks group).
- **Placement**: side face of a sturdy block only; `facing` is
  the outward normal of the clicked face (hook points away from
  its support wall). Support loss pops it with drop. Flowing
  water washes it away with drop [verify]; piston push destroys
  it with drop (push reaction destroy [verify]).
- **The circuit (the identity)**: string (`minecraft:tripwire`,
  128 states: `attached`/`disarmed`/`powered` × four connection
  booleans) laid in a straight horizontal line between two hooks
  that face each other. Maximum span **40 blocks** between hooks
  [verify exact count convention]. When an unbroken string line
  connects both hooks, both hooks and every string segment become
  `attached=true`. When any entity (player, mob, item, projectile
  [verify set]) intersects a string segment's volume, the whole
  circuit becomes `powered=true` for as long as contact lasts.
- **Power semantics**: a powered hook **strongly powers only the
  block it is attached to** (the support wall then relays 15 to
  adjacent components/wire) and **weakly powers adjacent redstone
  components** directly — the same profile as a lever, keyed to
  the attachment direction (`facing` opposite). It does not relay
  through other neighbouring solids.
- **Disarming**: cutting string with shears sets `disarmed=true`
  on that segment and the circuit does not activate (the classic
  jungle-temple trap bypass). Breaking string by hand, or breaking
  a hook, while the circuit is attached **triggers** a power pulse
  before the circuit breaks [verify pulse length]; breaking with
  shears does not. String drops itself when broken [verify loot
  under disarmed/explosion].
- **Generation**: jungle temples wire hooks + string to dispensers
  (arrow traps). No other natural source; crafting is the
  renewable route.

## 2. Current ZaCraftntion behaviour

- `grep -ri tripwire crates/` is empty. Nothing to audit — every
  behaviour above is missing, including the string block, so even
  a creative-placed hook row would be inert decoration.
- Ingredients are ready: `zc:string` exists as a material item
  (`crates/zc-items/src/lib.rs`), as do iron ingot, stick and the
  planks group, so the recipe is landable the day the item exists
  (shapeless-counts approximation of the shaped column, labelled).
- **Power host is boolean and direction-blind for sources**:
  `source_powers_direction` in `crates/zc-behavior/src/redstone.rs`
  returns true for `LEVER_ON`/`REDSTONE_BLOCK` in all six
  directions. A powered hook cloned from the lever arm would
  strongly power every neighbouring solid, not just its support
  wall — the exact defect already recorded in `lever.md`. The
  hook needs the same attachment-keyed strong/weak profile, which
  means the source query must learn per-state attachment direction
  (derivable from the state id if facing is encoded in allocation
  order).
- **No entity-standing/intersection seam**: behaviour cannot see
  entities, so "entity touches string" has no trigger producer.
  This is the shared seam already blocking pressure plates, big
  dripleaf tilt, sculk shrieker step-on and campfire contact
  damage. Tripwire is its hardest customer: the sensor volume is
  a line of up to 40 cells, any segment fires the whole circuit,
  and contact is continuous (powered while touched, not an edge).
- **No circuit solver**: nothing scans a line of cells to decide
  `attached`, validates facing pairs/span, or propagates
  `powered` across segments. The nearest existing machinery is
  redstone wire power recompute (flood over connected wire) and
  neighbour-change scheduling, but `neighbor_changed` is
  schedule-only — Java updates attachment/power the same tick, so
  a delay-1 circuit would visibly lag traps and could miss
  one-tick contacts entirely.
- **No wall-attachment placement**: `try_place` has the clicked
  face (log axis and piston facing already use it), but there is
  no sturdy-face predicate, no side-face-only gate, and no
  support pop with drop (shared with torch/ladder/sign family).
  A naive row would float on floors and ceilings.
- **Geometry**: the hook is a small wall plate + protruding hook
  whose shape flips with `attached`/`powered` [verify model
  variants]. Current meshing offers single-box `NonFull` extents
  (duplicated in physics) with the tile stretched over the box —
  the lever/candle approximation class Marwan rejected. The
  Faithful tile `tripwire_hook.png` is verified present in both
  f32/f64 clones (not yet bundled); the string tile
  `tripwire.png` likewise (animated strip in f32, crop frame 1).
- **Shears absent**: no shears item, so the disarm interaction
  (and its loot/trigger negatives) is unrepresentable; the
  use-on-block seam it needs is the shared one (axe strip, hoe
  till, bone meal, flint and steel).
- Allocation estimate if landed as a pair: hook 16 states /
  1 item / 1 tile + tripwire 128 states / 0 items (string item
  exists) / 1 tile. Whether to allocate all 128 string states
  (connection booleans are neighbour-derived) or a reduced set is
  an append-only decision that must precede the row.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Hook states | 16 (attached×facing×powered) | absent | H |
| String block | 128 states, span ≤40 | absent | H |
| Circuit solver | attach/power propagation same tick | none; neighbour updates schedule-only | H |
| Entity contact | any entity on any segment powers circuit | behaviour cannot see entities | H |
| Strong power | support wall only, weak elsewhere | source query all-directions boolean | H |
| Placement | side face, sturdy support, pop with drop | no sturdy-face predicate or pop | M |
| Disarm | shears cut, no trigger; hand break triggers | no shears, no use-on-block seam | M |
| Recipe | ingot+stick+planks → 2 | ingredients ready, item absent | L |
| Geometry | wall plate + hook, state variants | stretched inset box would fake it | M |
| Generation | jungle temple traps | no structures/dispenser | L |
| Sound/map/instrument | wood / NONE / bass [verify] | unset / unset / field absent | L |

## 4. Plan (dependency order)

1. **Allocation decision first**: hook+string as one family wave
   (never hook alone — an inert hook row fakes parity and the
   string is the sensor). Decide 128 vs reduced string states and
   state-id encoding so facing/attached/powered are derivable
   from the id without a descriptor lookup in the redstone query.
2. **Rows + recipe + tiles**: 16 hook states, string states,
   hook item, recipe ingot+stick+planks → 2 (shapeless labelled
   deviation), Faithful tiles bundled (string strip cropped).
   Props: 0/0, no collision, filterLight 0, push destroy, drop
   self (hook) / string (segment).
3. **Attachment-keyed power profile** (shared with lever fix):
   `source_powers_direction` learns strong-only-toward-attachment
   for lever and powered hook; pin tests that a powered hook does
   not relay through side solids but fires wire/piston beside it
   and relays through its support wall.
4. **Placement/support**: side-face-only gate + sturdy-face
   predicate + support pop with drop (family wave with wall
   torch/ladder/sign); string placement on any sturdy top [verify
   string support rules] with connection booleans derived from
   neighbours.
5. **Circuit solver on the immediate neighbour-update seam**:
   on any hook/string edit, rescan the line both ways (≤40),
   validate facing pair, set `attached` on hooks+segments;
   breaking attached string/hook emits the trigger pulse before
   detach. Same-tick, not scheduled.
6. **Entity-contact seam**: composition-root or behaviour-visible
   entity AABB query; each tick (or on entity move) test entities
   against attached string segment volumes, set circuit
   `powered` while any contact persists. Parameterise so pressure
   plates/dripleaf/shrieker reuse the query.
7. **Shears disarm** with the use-on-block seam: shears on string
   → `disarmed`, no pulse, string drop; hand break → pulse.
8. **Geometry**: multi-box wall plate + hook with cropped UVs and
   attached/powered variants; string as thin line segments with
   connection geometry (shared multi-box/connection wave).
9. **Generation last**: jungle temple trap wiring once structures
   and dispenser exist; creative/crafting-fed until then, labelled.

`--` recommended held until attach/power/disarm work end-to-end
with the attachment-keyed power profile; recipe/rows alone are
registration, not parity.

## 5. Owner questions

- Land hook+string rows inert now (registration-first, per
  2026-12-26 decision) or hold the pair until the circuit solver
  and entity-contact seam exist?
- String state allocation: full 128 now (append-only safe) or
  reduced set with a later migration?
- Entity-contact seam priority: tripwire is its hardest customer;
  pressure plates are the cheaper proving case — which lands first?
