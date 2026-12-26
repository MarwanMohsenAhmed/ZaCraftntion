# Brewing Stand — deep analysis

Block: `minecraft:brewing_stand`. ZaCraftntion: **absent
entirely** — no state, item, tile, recipe, or behaviour arm
names it (`grep -ri brewing crates/` is empty;
`docs/blocks/BLOCK-LIST.md` lists it unmarked). Allocation
needed, counts only, no ids claimed: **8 states / 1 item /
2 tiles**, plus a block entity, a GUI, a brew ticker, and the
entire potion/status-effect stack it exists to feed. Faithful
tiles `brewing_stand.png` + `brewing_stand_base.png` verified
present in both local clones (f32+f64), not bundled.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **8 states**: `has_bottle_0` × `has_bottle_1` ×
  `has_bottle_2`, all bool — one bit per bottle slot, purely a
  render mirror of the block entity's contents (bottles appear/
  disappear on the arms). Dump: 26.1 block 386, states
  9452–9459, default 9459; 1.21.11 block 385, states
  9251–9258. Rows identical: hardness **0.5**, blast **0.5**,
  stack 64, self-drop, `emitLight` **1** (the blaze rod glows
  faintly, always, even empty), `filterLight` **0**,
  transparent, `mineable/pickaxe`. The pickaxe is speed-only —
  no harvest gate, hand-mining still drops it `[verify]`.
  Map colour and note-block instrument `[verify]` against
  generator data; do not guess (workstation rows have burned
  us on invented map colours before).
- **It is a rod on a plate, not a cube**: model = a flat base
  plate, a central vertical blaze rod, and three arms ending
  in bottle holders; collision/outline is the union of those
  boxes, so you can step onto the plate and pass beside the
  rod. Exact box extents `[verify Mojang model]`. A single
  stretched tile on a full cube is the candle/lever fake class
  Marwan flagged on 2026-12-26; parity needs the multi-box
  model with the two tiles (rod/arm texture + base texture),
  and the `has_bottle_*` bits swapping bottle models in/out.
- **Block entity, 5 slots**: three bottle slots (bottom row),
  one ingredient slot (top), one fuel slot (blaze powder).
  Stored data: the five stacks, `BrewTime` (ticks remaining),
  and `Fuel` (0–20 brews remaining). Breaking the stand spills
  all contents as item drops; the block itself drops itself.
- **Brewing cycle (the identity)**: with blaze-powder fuel
  loaded, a valid ingredient, and at least one bottle the
  ingredient can transform, brewing runs **400 ticks (20 s)**
  with a progress arrow + bubble animation, then the
  ingredient is consumed (one item, regardless of 1–3 bottles
  — brewing three at once is the efficiency point) and every
  transformable bottle advances one recipe step. Removing or
  swapping the ingredient mid-brew resets the timer; removing
  bottles does not refund the ingredient once consumed.
  Fuel: one blaze powder = **20 brews**, consumed into the
  `Fuel` counter when needed, not per-brew from the slot.
- **Recipe graph, not a recipe list**: bottles carry a potion
  type as per-stack data and ingredients transform it —
  water bottle + nether wart → awkward potion (the base for
  almost everything); fermented spider eye corrupts (e.g.
  water → weakness directly, the one no-wart path); effect
  ingredients (sugar → swiftness, blaze powder → strength,
  glistering melon → healing, spider eye → poison, etc.);
  modifiers: redstone extends duration, glowstone raises
  level, gunpowder → splash, dragon's breath → lingering.
  Extended and amplified are mutually exclusive; some potions
  accept only one modifier. The full table is data, ~50+
  transforms, and every output is a **stack-size-1 item with
  a potion-contents payload** (type + duration/level, later
  custom effects/colours).
- **Automation**: hoppers feed the ingredient slot from above,
  blaze powder from the sides, and extract finished bottles
  from below; a comparator reads an analog signal derived
  from contents `[verify exact formula]` — this is one of the
  few non-container analog sources, and it needs the analog
  output channel daylight detector / target / sculk sensor
  also wait on.
- **Recipe**: 1 blaze rod + 3 cobblestone. Neither half
  exists here in usable form: no blaze rod item (no blaze mob,
  no Nether), cobblestone exists. No substitute — creative-
  only until the blaze chain lands. Generated in igloo
  basements `[verify other structures]`.
- **Job site**: the brewing stand is the cleric villager's
  workstation; placing/breaking it claims/releases the
  profession. Our villagers have no professions/POI system.
- **Negatives pinned**: not waterloggable; no support
  requirement — it can float `[verify]`; pistons cannot push
  it (block-entity blocks are immovable in Java, despite the
  nominal push reaction); bottles cannot be inserted by hand
  without the GUI (no right-click bottle swap); splash/
  lingering conversion happens in-stand, never by throwing;
  an invalid ingredient simply never starts (no fuel burn);
  brewing does not need light, sky, or heat from below —
  lava underneath does nothing.

## 2. Current ZaCraftntion behaviour

- Nothing. No registry row, item, tile, props arm, recipe, or
  behaviour. The workstation rows that do exist
  (`cartography_table`/`loom`/`barrel`, builtin.rs) are
  `opaque_cube(..., 2.5, ToolTag::Axe)` clones — cloning that
  template here would be wrong on five axes at once: hardness
  2.5 vs 0.5, axe vs pickaxe, opaque vs transparent/
  filterLight 0, emission 0 vs 1, full cube vs plate+rod.
- Every substrate it needs is absent, verified by grep:
  no block-entity store (barrel/furnace/chest analyses record
  the same wall), no container GUI, no per-tick active-BE set
  (furnace/campfire/catalyst share this), no per-stack item
  payload (`ItemDef`/stacks carry no potion-contents — the
  banner/shulker/head-profile wall), no status-effect system
  (beacon analysis: effects have no producer or consumer), no
  hopper, no comparator/analog channel, no villager
  professions.
- Feedstock absent: no blaze rod, blaze powder, glass bottle,
  water bottle, potion/splash/lingering items, nether wart
  item (the crop itself is unimplemented; only
  `nether_wart_block` exists), and most effect ingredients
  (fermented spider eye, glistering melon, magma cream,
  rabbit's foot, phantom membrane, turtle shell, dragon's
  breath…). Sugar/gunpowder/redstone/glowstone dust chains
  are likewise partial or absent.
- What does exist and helps: the scheduled/random-tick hosts
  and seeded RNG (a brew timer is a scheduled/active tick,
  not random); emission + filterLight are already row fields
  (emission 1 / opacity 0 is expressible today); the
  multi-box model work queued for lever/candle/stairs is the
  same geometry seam the plate+rod+bottles need.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 8 (`has_bottle_0..2`) | none | allocate 8, BE-mirrored |
| Hardness/blast/tool | 0.5/0.5, pickaxe speed-only | absent (workstation clone would give 2.5/axe) | clone trap pinned |
| Light | emit 1, filter 0, transparent | absent | row-expressible today |
| Model/collision | base plate + rod + 3 arms, bottle models per state | full-cube only | multi-box seam |
| Contents | BE, 5 slots, spill on break | no BE store | BE + save v2 |
| Brewing | 400-tick cycle, fuel 20/powder, ingredient ×1 for ≤3 bottles | nothing | active-BE ticker |
| Potion data | per-stack contents payload, stack 1 | no per-stack payload | item-payload wall |
| Effects | full status-effect system | none | shared with beacon/food |
| Automation | hopper sides, comparator analog | no hopper/comparator/analog | redstone queue |
| Recipe | blaze rod + 3 cobblestone | no blaze rod | blaze/Nether chain |
| Villager | cleric job site | no professions | POI system |

## 4. Dependency-ordered plan

1. **Row + tiles (registration wave, inert-labelled)**: 8
   states, 1 item, 2 Faithful tiles, props 0.5/0.5 pickaxe
   no gate, emission 1, opacity 0, transparent, self-drop,
   push immovable. Only honest if labelled inert like barrel
   was — it must not read as parity. Owner call: land inert
   now (registration-first, 2026-12-26) or hold for the BE
   wave so the `has_bottle_*` bits are never dead states.
2. **Multi-box model**: plate + rod + arms + per-slot bottle
   models keyed on `has_bottle_*`, shared meshing/physics
   extents — same seam as lever/candle/lantern.
3. **Block-entity store + save v2 + container GUI**: 5 slots
   with slot-type validation (bottles only below, ingredient
   top, blaze powder fuel), spill-on-break, `has_bottle_*`
   sync from contents. Shared with furnace/chest/barrel;
   furnace is the higher-leverage first BE.
4. **Per-stack item payload + potion items**: glass bottle,
   water bottle, potion/splash/lingering with contents
   component, stack 1, drink/throw behaviour. This is the
   banner/shulker payload wall — design once.
5. **Status effects**: effect registry, duration/level,
   apply/expire on player + mobs, HUD icons. Shared with
   beacon, food, wither rose, suspicious stew.
6. **Brew ticker + recipe graph**: active-BE set, 400-tick
   cycle, fuel counter 20/powder, transform table as data,
   timer reset rules, progress/bubble UI. Pin tests: 1
   ingredient brews 3 bottles; invalid ingredient burns no
   fuel; mid-brew ingredient swap resets; awkward-first
   graph edges; redstone/glowstone exclusivity.
7. **Feedstock chains**: blaze mob + rod/powder (Nether),
   nether wart crop, glass bottle recipe (3 glass → 3),
   effect ingredients. Recipe unblocks here.
8. **Automation + job site**: hopper slot routing, comparator
   analog output `[verify formula]`, cleric POI claim/
   release with the villager-profession system.

## 5. Architecture blockers / owner questions

- **Inert row now vs hold**: registration-first says land the
  8 states; but unlike barrel (1 state), 7 of these 8 states
  are unreachable without the BE, and the block's whole
  identity is the brew cycle. Recommend: land only with an
  explicit inert label, or hold until the furnace BE wave
  defines the store — owner's call.
- **Potion payload shape**: potion contents are the first
  per-stack data with gameplay semantics (not just cosmetic
  like banner layers). Whether the payload system is a
  general component map or typed per-item data decides
  banner/shulker/head/enchant design too — decide once,
  before step 4.
- **Effect system queue position**: brewing, beacon, food,
  and several mob attacks all wait on status effects; it is
  a system wave of its own, not a brewing-stand sub-task.
- `--` held until: BE + GUI + brew cycle + potion payload +
  at least the awkward→effect→modifier graph + recipe chain
  work end-to-end. Model/automation/job-site may be named
  deferrals only by owner's explicit criteria decision.
