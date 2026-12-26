# Block of Redstone — deep analysis

Block: `minecraft:redstone_block`. ZaCraftntion state 793
(`zc:redstone_block`, landed in the working tree concurrently
with this analysis), item `zc:redstone_block`, tile 318,
Faithful in both packs. Allocation needed: **0 states /
0 tiles / 0 items** — the cube exists; its identity, emitting
power, does not.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **1 state**, no properties. Dump: block 475 (26.1) / 473
  (1.21.11), hardness **5.0**, blast resistance **6.0**, stack
  64, `filterLight` 15 (opaque), full cube, drops itself.
  Mineable with any pickaxe; hand/wrong tool drops nothing
  (harvest gate). Metal sound group. Map colour COLOR_RED
  (28). Note-block instrument bass drum `[verify]`.
  Non-flammable, not fuel.
- **Power source (the identity)**: a constant power component.
  It supplies power level **15** to adjacent redstone dust
  and activates adjacent mechanisms (piston, lamp, TNT,
  dispenser…) on all six faces, and **strongly powers
  adjacent opaque blocks**, so components on the far side of
  such a block activate too. It never turns off, needs no
  support, and emits no light.
- **Movable power source**: piston push reaction is normal —
  this is the block's second identity. Pushing it into place
  powers a circuit; pulling it away (sticky piston) depowers
  it, including quasi-connectivity effects on pistons two
  cells away. A redstone block on a moving piston does not
  power anything mid-transit `[verify]`.
- **Recipes**: 9 redstone dust → 1 block (3×3, table), and
  1 block → **9 dust** (shapeless, inventory-legal). Storage
  is fully reversible with no loss.
- **Beacon base**: counts as a beacon pyramid base block
  (with iron/gold/emerald/diamond/netherite blocks).
- Generation: none natural; ancient-city / trial-chamber loot
  and redstone-component structures only `[verify]`.

## 2. Current ZaCraftntion behaviour

- Static row exact: `opaque_cube(5.0, Pickaxe)` state 793,
  blast 6.0, map 28, Metal sound, wood-tier gate +
  `requires_correct_tool`, tile 318 both packs, stack-64
  item, 9 dust → block recipe (`needs_table: true`, correct
  for 3×3).
- **Emits no power at all.** `source_powers_direction` in
  `crates/zc-behavior/src/redstone.rs` recognises only
  `LEVER_ON` and lit `REDSTONE_TORCH`. A redstone block
  beside dust, a lamp, TNT, or a piston does nothing.
- Naming trap that likely caused it: `is_redstone_block(state)`
  in `crates/zc-behavior/src/lib.rs` means "participates in
  scheduled redstone updates" (wire/torch/lever/lamp) and
  deliberately does **not** include `builtin::REDSTONE_BLOCK`.
  Anyone wiring the block by name will either miss it or
  wrongly schedule it every neighbour change.
- It *is* a conductor by derivation (full cube + opaque), so
  a lever can strongly power it and it relays — the one
  redstone behaviour it has is the one Minecraft also has,
  but for the wrong reason: in Minecraft it is a source
  first, conductor second.
- Reverse recipe (block → 9 dust) missing: storage is
  one-way, dust invested cannot be recovered.
- Piston push: default push reaction (movable) — correct,
  but moving it triggers no power re-evaluation at the new
  position because it emits nothing anywhere.
- No beacon system, so base-block membership is unrecorded;
  no `instrument` field (shared note-block gap).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row / tile / item | 5.0/6.0, gate, metal, map 28 | exact | — |
| Power emission | 15, all 6 faces, strong | none | **identity** |
| Strong-power relay through neighbour | yes | only if lever-powered itself | high |
| Movable source (piston) | powers/depowers on move | inert | high |
| Reverse recipe | block → 9 dust | missing | medium |
| Beacon base | yes | no beacon/record | low |
| Instrument | bass drum `[verify]` | no field | low |

## 4. Plan (dependency order)

1. **XS**: add `REDSTONE_BLOCK` arm to
   `source_powers_direction` (all directions, like lever).
   This single arm lights dust (15), lamps, TNT priming, and
   pistons through the existing `is_neighbor_powering` /
   `compute_wire_power` / `is_strongly_powered_solid` paths,
   and neighbour wake-up already schedules reactive
   components beside any edited solid. Rename or document
   `is_redstone_block` vs the block to kill the trap.
2. **XS**: reverse recipe 1 block → 9 dust,
   `needs_table: false`.
3. Tests: dust beside block = 15 decaying; lamp/TNT/piston
   activation; strong relay through stone; removal depowers;
   piston pushes block into/out of a circuit.
4. Record beacon-base membership when beacon lands (explicit
   set, never derived); instrument with note-block field.

## 5. Owner questions

- `--` after emission + reverse recipe + tests (recommended:
  yes — identity is fully covered by those; beacon/instrument
  are consumers, not the block).
- Emission-profile schema (level + strong per direction)
  vs hard-coded arm now: arm now, schema when
  repeater/comparator/observer force it.
