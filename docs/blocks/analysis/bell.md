# Bell — deep analysis

Block: `minecraft:bell`. ZaCraftntion: **absent entirely** — no
state, item, tile, or behaviour arm names it (`grep bell crates/`
hits only unrelated words; `docs/blocks/BLOCK-LIST.md` line 867
lists it unmarked). Allocation needed, counts only, no ids
claimed: **32 states / 1 item / 3 tiles**, plus a block entity
(swing animation + resonance), a villager POI/meeting-point
system, and the Glowing status effect. Faithful tiles
`bell_bottom/side/top.png` verified present single-frame in both
local clones (f32 32×32, f64 64×64), not bundled in either pack.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **32 states**: `attachment` (floor/ceiling/single_wall/
  double_wall) × `facing` (N/S/W/E) × `powered`. Dump: 26.1
  block 848, states 20805–20836, item 1363; 1.21.11 block 846,
  states 20603–20634. Identical rows. Hardness **5.0**, blast
  **5.0**, stack 64, self-drop, `emitLight` 0, `filterLight`
  **0** (transparent — light passes through; a full-cube clone
  would darken the cell), map colour **30 GOLD**, note-block
  instrument harp (default), sound type `anvil` in Java (not
  metal — Bedrock differs), not flammable, does not catch fire
  from lava, **not waterloggable in Java** (Bedrock yes — do not
  allocate a wet half).
- **Tool**: pickaxe required for the drop (any tier; hand/other
  tools drop nothing), pickaxe-fastest. Clone trap: hardness 5.0
  matches anvil/conduit rows, but blast is 5.0, not anvil's
  1200 or conduit's 3.0.
- **It is a block entity, not a cube**: the bell body swings on
  its frame when rung (animated BE render, like chest/sign), and
  the BE carries the ringing/resonance timers. The three
  Faithful tiles skin the frame/body parts of that model;
  meshing one stretched cube tile is the candle/lever fake class.
  Collision is a multi-box union per attachment (dump shapes:
  centred body boxes plus a support arm reaching the anchor
  face; double_wall spans both side walls). Outline ≠ full cube
  on every form.
- **Attachment placement**: clicked face decides the form —
  top face → floor, underside → ceiling, side face →
  single_wall, or double_wall when the opposite side also has a
  sturdy support. `facing` derives from player yaw / wall
  direction. It can attach to trapdoors and breaks if the
  trapdoor opens. If the support block is broken or moved, the
  bell pops and drops itself. Java piston rule: **destroyed
  (drops) when pushed, never pulled** — `PushReaction::Destroy`
  semantics, not Normal and not Block.
- **Ringing (the identity)**, four triggers in Java:
  1. **By hand**: use-click on the bell body (not the frame),
     and only from certain angles relative to `facing` — wrong
     angle is a silent no-op (villagers are exempt from the
     angle rule).
  2. **Redstone**: rings **once** on the rising edge; the
     `powered` state tracks the signal (observers can read it),
     holding the signal on does not re-ring. The bell itself is
     transparent and **cannot be powered / does not conduct** —
     it is a consumer only, never a relay.
  3. **Projectile**: any damage-dealing projectile hit rings it
     (Java). Dropped-item ringing is Bedrock-only — pinned
     negative.
  4. **Villager**: only during raids, a villager rushes to ring
     the claimed village bell.
  Ringing emits a sculk-sensor vibration at frequency **11**
  (calibrated-sensor raid detector), plus the bell sound
  (`block.bell.use`, attenuation 16) and swing animation.
  Observers cannot detect hand/projectile ringing, only the
  `powered` edge — pinned negative.
- **Villager effects**: on ring, villagers within **32 blocks**
  run to the nearest bed within 32 blocks immediately, even
  with no raid; sleeping villagers wake. This is a behaviour
  override on the villager AI, not a property of the block row.
- **Raid resonance (Java)**: if any raid mob is within a
  **32-block sphere** when rung, **all** raid mobs within
  **48 blocks** get Glowing for **3 seconds** (60 ticks) with
  highlight particles and a resonating sound. Raid mobs need not
  be in an active raid — mansion/outpost illagers and natural
  witches count. The trigger radius (32) and effect radius (48)
  differ — collapsing them is the classic bug.
- **Meeting-point POI**: a claimed bell is a village POI and
  gathering site. Villagers detect it within 48 blocks
  horizontal / 6 vertical, claim within 6 taxicab with a valid
  path (babies never claim/ring); a bell placed within 48 of a
  claimed bed's pillow auto-claims in the afternoon
  (9000–12000t) with green particles. Claimed bells anchor the
  village centre and afternoon gathering. This is the
  POI/claim system shared with beds and job sites, not bell
  code.
- **Source**: **cannot be crafted**. Generates at village
  meeting points (all variants); renewable only via trading
  (apprentice armorer 50% / toolsmith / weaponsmith 100%,
  36 emeralds, 12 in stock); ruined-portal chest loot 1.5%.
  Piglins run to inspect a dropped bell item for 6 s (Java) —
  item-side consumer, deferred with piglins.
- **Negatives pinned**: no comparator output, no GUI, no
  redstone output of its own, no waterlogging (Java), no
  dropped-item ringing (Java), frame clicks don't ring,
  wrong-angle hand clicks don't ring, held redstone doesn't
  re-ring.

## 2. ZaCraftntion today

- Nothing: no `zc:bell` state/item/tile/recipe (recipe correctly
  absent forever — uncraftable), no BE store at all
  (`grep block_entity crates/` empty), no use-on-block seam
  (`zc-sim` `try_place` hard-codes only the lever toggle), no
  projectile engine, no status-effect system (Glowing has no
  producer or consumer), no audio, no particles, no POI/claim
  system, no villages/structures, no raids/illagers/witches,
  no trading.
- The villager that exists is a placeholder body with
  wander/flee AI (`zc-entities` `EntityKind::Villager`,
  "trading deferred") — no beds claimed, no home, no sleep, no
  pathfinding to a meeting point. Every bell consumer is absent;
  only the row geometry is landable today.
- Redstone: `neighbor_changed` is schedule-only (delay-1), and
  `is_redstone_reactive` has no bell arm. A naive row would
  either never ring from redstone or, if wired as a conductor
  by the opaque-cube derivation, wrongly relay power — the bell
  must be an explicit non-conductor consumer with edge
  detection on `powered`.
- Support/pop: no sturdy-face predicate; torch/lever float
  forever today. Bell pop-with-drop on support loss (and
  trapdoor-open, once trapdoors exist) rides that shared seam.
  `PushReaction::Destroy` exists in the registry enum, so the
  piston rule is representable as data once the row lands —
  verify the piston engine honours Destroy-with-drop for a
  non-plant block.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 32 (attachment×facing×powered) | none | allocate 32 |
| Item / tiles | 1 item, 3 Faithful tiles | none | bundle tiles, add item |
| Row data | 5.0/5.0, filterLight 0, map 30, anvil sound, pickaxe gate | — | explicit arm, no cube clone |
| Model | BE swing animation, multi-box per attachment | single-box meshing | BE render pass + union shape |
| Placement | clicked-face form + double_wall detection + yaw facing | one-cell verbatim place | placement-context seam |
| Support | pop+drop on support loss/trapdoor open | floats (no predicate) | sturdy-face + immediate pop |
| Piston | Destroy+drop, never pulled | enum exists, unverified | pin test |
| Hand ring | use-click body only, angle-gated | no use seam | use-on-block + hit-part/angle |
| Redstone ring | rising edge once, `powered` tracked, non-conductor | schedule-only, no arm | edge consumer, explicit non-conductor |
| Projectile ring | damage projectiles ring | no projectiles | projectile engine consumer |
| Villager panic | ≤32 run to bed, wake sleepers | placeholder wander/flee | villager AI + beds |
| Resonance | raid mob ≤32 → all ≤48 Glowing 60t | no effects, no illagers | status effects + raid roster |
| POI | claim/gather/village centre | no POI system | shared POI wave (beds/jobs) |
| Source | village gen, trade 36 emeralds, portal loot | creative-only | structures + trading |
| Sound/vibration | bell sound, sculk freq 11 | no audio/vibration bus | audio + game-event bus |

## 4. Plan (dependency-ordered)

1. **Row + tiles + item** (registration-first, labelled
   creative-only): 32 states with explicit props arm (5.0/5.0,
   filterLight 0, map 30, pickaxe gate, `PushReaction::Destroy`,
   non-conductor, spawn_surface false), 3 Faithful tiles
   bundled, item row. Interim model is a named fake until the
   BE render pass; do not claim parity.
2. **Placement + support**: clicked-face attachment solver
   (incl. double_wall opposite-support check), yaw facing,
   sturdy-face predicate, immediate pop-with-drop. Shared with
   torch/button/sign family — land once.
3. **Ringing core**: use-on-block seam with hit-part + angle
   gate, redstone rising-edge consumer writing `powered`,
   BE-lite swing/resonance timers, bell sound when audio
   lands, sculk vibration freq 11 when the game-event bus
   lands.
4. **Villager consumers**: beds/claim/POI system first, then
   panic-to-bed ≤32 + wake, afternoon gathering, raid
   bell-ringing. Bell is a customer of the POI wave, not its
   driver.
5. **Resonance**: status-effect core (Glowing) + illager/witch
   roster + raid system; pin the 32-trigger / 48-effect /
   60-tick numbers.
6. **Sources**: village generation with meeting-point bell,
   smith trades, ruined-portal loot. No recipe ever.

## 5. `--` criteria and owner questions

`--` held until: attachment placement + support pop, hand ring
(angle-gated) + redstone edge ring with `powered` tracking,
swing animation, and villager panic-to-bed work end-to-end;
resonance and POI claiming may be named deferrals only if
Marwan agrees they are not identity. Owner questions: inert
row now vs hold for the use/POI seams; whether resonance
(Glowing) blocks `--` or rides the status-effect wave; BE
render pass queue position vs chest/sign.
