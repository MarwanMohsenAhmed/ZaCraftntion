# Creeper Head — deep analysis

Status: studied 2026-12-26. `creeper_head` is absent from
ZaCraftntion: no floor or wall states, no item, no texture, no creeper
mob to wear it against, and no charged creeper to obtain it from. It is
listed in BLOCK-LIST beside `creeper_wall_head` and the other six head
kinds. This document is analysis only: it allocates no IDs, changes no
code or BLOCK-LIST, and does not claim the block is done (`--`).

The honest allocation is **32 floor states + 8 wall states, 1 shared
item, and entity-skin head-face textures that do not exist in our
Faithful packs**. The full family is 7 head kinds × (32 + 8) =
**280 states and 7 items**, sharing one descriptor, placement rule,
model, and powered-state machinery. Landing `creeper_head` as a green
full cube would fake parity in the same way already rejected for
lever/candle approximations: rotation, wall form, disguise, source,
and note-block sound are the block's identity.

Target edition: **Java Edition**. Bedrock differences are noted only
where cloning them would be a trap.

Sources used:

- Minecraft Wiki, “Head” (Java behaviour, obtaining, disguise,
  crafting consumers, and note-block exception).
- Local PrismarineJS `minecraft-data` dumps for 1.21.11 and 26.1
  (`blocks.json` and `items.json`; creeper-head rows are identical in
  properties and state shape).
- Faithful 32x/64x sparse clones and bundled packs (texture inventory).
- Current ZaCraftntion code in `zc-registry`, `zc-meshing`,
  `zc-physics`, `zc-sim`, `zc-items`, `zc-entities`, and `zc-behavior`.
- Sibling analyses `zombie_head.md`, `skeleton_skull.md`,
  `wither_skeleton_skull.md`, `dragon_head.md`, and `player_head.md`
  for shared family constraints; creeper-specific differences are
  called out explicitly below.

## Verdict

The creeper head is a **rotatable trophy, disguise, crafting
ingredient, and note-block instrument**, not a cube. In Minecraft it
renders as an 8/16 head model using the creeper entity texture, sits
on a floor at 16 yaw rotations or on a wall as a separate block, can
be worn in the helmet slot to halve creeper detection range, is
consumed by two crafting routes, and makes a note block hiss. Its
only survival source is recursive and unusually demanding: **a creeper
must be killed by another creeper's charged explosion**.

None of the four main systems exists yet:

1. **Rotated sub-box geometry.** Meshing/physics still use one
   axis-aligned box per state; there is no yaw-rotated model emission.
2. **Entity textures.** Our Faithful clones/packs contain block tiles,
   not `textures/entity/creeper/creeper.png` or cropped head faces.
3. **Equipment and creeper AI.** There are no armour/helmet slots and
   no creeper entity whose detection range could be halved.
4. **Charged-creeper source chain.** There is no creeper, lightning,
   charged state, mob explosion, entity explosion damage, or
   one-head-per-explosion selection rule.

The correct interim is therefore to hold the row until the shared
multi-box/rotation geometry wave and entity-texture path exist, then
land the head family from one descriptor. A creative-only rotated
trophy can be a labelled interim after that; it is not `--` while the
disguise and survival source remain absent.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition creeper head |
|---|---|
| Floor block | `creeper_head`: `powered` × `rotation` 0–15 = **32 states** |
| Wall block | `creeper_wall_head`: `facing` north/south/west/east × `powered` = **8 states** |
| Dump identity | 26.1 floor block 461, states 11075–11106, default 11091; wall block 462, states 11107–11114, default 11108. 1.21.11 floor block 459, states 10873–10904; wall block 460, states 10905–10912 |
| Item form | One shared `creeper_head` item for both forms; 26.1 item 1238, 1.21.11 item 1237; stacks to 64 |
| Item categories | `equippable` and `vanishing` in both dumps |
| Hardness / blast resistance | **1.0 / 1.0** for both forms |
| Tool / harvest gate | No effective tool in the dump (`material: default`); hand breaks and harvests it, no correct-tool gate |
| Light | Emission 0, `filterLight` 0; floor form is transparent in the dump. Wall form says `transparent: false` but still filters 0, so do not clone that flag into light opacity |
| Waterlogging | None: neither form has a `waterlogged` property in Java |
| Collision / outline | Half-block head shape, 8×8×8 sixteenths; floor form centred horizontally and resting on the cell bottom, wall form offset toward its supporting wall and raised `[verify exact floor/wall boxes against Mojang model/data]` |
| Sound | Stone sound type on the Wiki head page |
| Map colour | Not present in the local dump; do not guess `[verify]` |
| Flammable / fuel | Not a fuel; flammability values are not in the dump `[verify before landing props]` |
| Push reaction | Family analyses pin heads as piston-`Destroy` rather than normally movable `[verify creeper row against Mojang data before coding]` |
| Support | No continuing support requirement is expected for heads; removing floor/wall should not pop it `[verify]` |
| Fluid interaction | Heads can be broken by fluids and drop themselves unless destroyed by lava (Wiki family rule) |
| Explosion drop | A placed head destroyed by an explosion always drops itself `[verify loot-table condition]` |
| Note-block instrument | Creeper `primed` hiss, **not** an ambient sound; see §1.6 |

The default-state IDs imply the usual unpowered default with a
non-zero encoded rotation/facing offset in dump ordering; do not infer
the semantic default rotation from the raw default ID alone. Rotation
sign, zero direction, and placement quantization must be verified
against Mojang placement behaviour before implementation.

### 1.2 Placement, rotation, and powered state

- Placing on top of a block gives the floor form in one of **16
  directions**, quantized in 22.5° steps from the placer's yaw, with
  the face oriented toward the placer `[verify sign/offset]`.
- Placing against a side gives `creeper_wall_head` in one of four
  cardinal directions, facing away from the wall.
- Heads can be placed on top of or beside other heads by
  shift-clicking (sneak-place), like signs. ZaCraftntion currently has
  no general sneak-bypass/use-on-block placement seam, so this is not
  free once the row exists.
- There is no ceiling-hung form. The exact result of clicking a
  ceiling/bottom face must be verified rather than assumed.
- Breaking either form drops the single shared item. Custom-name
  preservation, if implemented for named blocks, belongs to the
  block-entity/item-payload decision; do not silently drop identity
  data if names are added later.
- `powered` mirrors redstone power for both forms. Unlike dragon and
  piglin heads, a powered creeper head has **no jaw/ear animation**.
  The bit still matters for state parity and observer-visible changes;
  do not drop it and do not invent a hiss or swelling animation.
- Wearing/moving likewise does not animate a creeper head. Only the
  dragon/piglin rows need the animated-when-powered/worn flag in a
  family descriptor.

### 1.3 Model and texture — no block tile exists

The placed and worn models use the creeper **entity texture**, not a
`textures/block/creeper_head.png` tile. The head is an 8×8×8 model
whose faces are cropped from the entity skin's head region. Whether an
overlay/hat layer contributes for the creeper texture must be checked
from the actual model/skin; do not clone the player/zombie overlay
assumption.

Verified locally:

- `find ~/workspace/faithful-ref -iname '*creeper*'` returns no
  creeper texture, and the sparse clones do not carry an entity
  texture tree.
- The bundled Faithful 32x pack currently contains hundreds of block
  tiles but no creeper-head tile; the same block-tile route used by
  ordinary cubes cannot supply this block.
- Therefore `cubes2.py`-style “copy one Faithful tile onto six faces”
  is impossible without first extending the texture source.

Honest options:

1. Extend the Faithful sparse clones to the needed
   `textures/entity/` skins, then crop the six head faces per head at
   pack-build time. Bundle only the faces actually used and keep the
   existing Faithful credit/licence handling.
2. Allocate six atlas tiles for the creeper head (42 across the
   family if every face is distinct) and emit a yaw-rotated 8/16 box
   in `zc-meshing`. The outline/collision can remain an axis-aligned
   half-block box, but the rendered model must rotate through all 16
   steps.
3. Rejected: one stretched green face tile on an axis-aligned inset
   box. That erases the face orientation, makes most rotations wrong,
   and repeats the lever/candle defect class.

The item/inventory presentation also needs the head model or an
equivalent three-dimensional item rendering path; a flat green square
would not be parity. Worn rendering needs the same model attached to
the helmet slot once equipment/player rendering exists.

### 1.4 Wearing it — creeper disguise

- The item equips in the helmet/head slot and provides no armour
  points.
- While worn, **creepers' detection range against the wearer is
  reduced to 50%** of normal. This stacks with the detection
  reductions from sneaking and Invisibility.
- It does not make the wearer invisible, does not affect other mob
  species, and should not be assumed to cancel an already-primed
  creeper or an existing target lock `[verify exact AI interaction]`.
- Wearing any head hides the player's waypoint on the Java locator
  bar. That is a separate consumer; do not confuse it with Bedrock's
  locator-map invisibility.
- A dispenser can equip a head onto a player, mob, or armour stand
  with an empty helmet slot in the cell it faces.
- Only Curse of Binding and Curse of Vanishing can be applied, and
  only through an anvil; this follows the dump's `equippable` +
  `vanishing` categories.

ZaCraftntion has no equipment slots, armour, dispenser, armour stand,
locator bar, invisibility, or creeper. `EntityKind` contains only
`Pig`, `Zombie`, and `Villager`; a test explicitly asserts
`EntityKind::from_key("zc:creeper") == None`. There is consequently no
creeper detection constant or per-target multiplier to hook. The
future creeper AI must query the target's worn head and apply exactly
`0.5×` before/with the sneak and invisibility modifiers in Minecraft's
order `[verify composition order and rounding]`.

### 1.5 Survival source — charged creeper kills a creeper

- A creeper head drops when a **creeper is killed by a charged
  creeper's explosion**. The exploding charged creeper is not its own
  victim for this rule; another creeper must die in the blast.
- In Java, if one charged explosion kills several eligible mobs, only
  **one head total** drops, from a randomly chosen eligible mob.
  Bedrock dropping every eligible head is explicitly not to be cloned.
- TNT, an uncharged creeper explosion, ordinary player kills, and
  Looting do not substitute for the charged-creeper kill attribution.
- There is no crafting recipe for the head itself and no ordinary
  structure-loot source pinned by the Wiki obtaining section.
- Making the source in Survival also implies the wider chain:
  thunderstorm/lightning or Channeling trident, charging a creeper,
  creeper fuse/explosion behaviour, entity damage and kill
  attribution, and the one-head selection across all eligible deaths
  in that explosion.

ZaCraftntion currently has none of that chain. TNT behaviour is
block-focused and does not provide mob explosion damage/kill
attribution; behaviour code cannot yet see entities for this rule.
Until the chain lands, any creeper head row is creative-only and must
be labelled that way rather than given a fake recipe or mob drop.

### 1.6 Crafting consumers

The head is consumed by two distinct recipes:

1. **Creeper Charge Banner Pattern:** paper + creeper head. This is
   creeper-specific; another head does not substitute.
2. **Firework Star:** any head + gunpowder + any dye, producing the
   creeper-face explosion shape. Here `creeper_head` is one member of
   the any-head ingredient set, not a unique requirement.

Neither consumer exists in ZaCraftntion: there is no banner/loom
pattern system, firework star/rocket system, gunpowder item, or dye
family sufficient for the recipe. These should be recorded as
descriptor data (`banner_pattern = creeper_charge`,
`firework_shape = creeper`) so a future crafting wave does not need to
rediscover them, but they do not justify landing an inert cube now.

### 1.7 Note block — the family exception

A head above a note block replaces the instrument with that mob's
ambient sound. Creeper is the exception because creepers have no
ambient sound: the note block plays the creeper **`primed` hiss**
instead. The block below the note block does not change the mob sound.

ZaCraftntion's note block is one inert state (`NOTE_BLOCK = 603`)
with no instrument field, mob-head lookup, pitch handling for this
case, or audio engine. Mojang's hiss sample must not be bundled; this
consumer waits on the same original/licensed audio decision as other
note-block sounds. Record the sound identity as `creeper_primed`, not
`creeper_ambient`, so the exception is not lost.

## 2. Current ZaCraftntion behaviour

- Absent entirely as a block/item: searching `crates/` for `creeper`
  finds only the entity test asserting that `zc:creeper` is not an
  entity kind. BLOCK-LIST names `creeper_head` and
  `creeper_wall_head`; no registry, item, tile, recipe, or behaviour
  row exists.
- Registry IDs are append-only and a concurrent wave is changing the
  current count, so this analysis deliberately claims no future state
  IDs. The allocation size is fixed even though the base is not:
  40 states and 1 item.
- Placement has useful pieces but not the head rule:
  `zc-sim::interaction::try_place` receives `hit.face`, log placement
  already derives an axis from the clicked face, and `PlayerState`
  carries yaw/`look_direction()`. However, orientation derivation is
  only dominant-axis facing for pistons/command blocks; there is no
  16-step yaw quantization, floor-vs-wall form selection, or general
  sneak-place bypass.
- Meshing emits axis-aligned boxes through `BoxExtents` /
  `non_full_extents`; physics duplicates the extents table in
  `zc-physics::shapes`. There is no rotated-box emission, entity-skin
  UV crop, or shared model descriptor for meshing + physics.
- Redstone power queries exist (`is_lamp_powered` and related
  strongly/weakly powered checks), so mirroring a `powered` bit is
  comparatively cheap after states exist. Exact update timing still
  belongs to the shared immediate-neighbour-update question because
  observers can see the bit change.
- Entities are pig/zombie/villager only. Zombie detection is a flat
  `ZOMBIE_CHASE_RANGE = 16.0`; there is no creeper fuse, explosion,
  charged flag, lightning, equipment, or detection multiplier.
- Note block, banner patterns, fireworks, dispenser equipping, and
  locator waypoint hiding are absent or inert as described above.

## 3. Gap table

| # | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| 1 | 32 floor + 8 wall states; 16-step yaw rotation | Absent; no yaw quantization or form selection | Identity |
| 2 | 8/16 entity-skin head model, rotated rendering | No entity texture cloned; mesher axis-aligned only | Identity (visual) |
| 3 | Wearable; creeper detection range ×0.5 | No helmet slot and no creeper AI | Identity |
| 4 | Creeper killed by charged creeper drops head; Java max 1 head/explosion | No creeper/lightning/charged state/entity explosion attribution | Survival source |
| 5 | Note block plays creeper primed hiss | Note block inert; no instrument/audio path | Consumer |
| 6 | Paper + head → Creeper Charge Banner Pattern | No banner pattern/loom system | Consumer |
| 7 | Any head + gunpowder + dye → creeper-face Firework Star | No fireworks/gunpowder/dye route | Consumer |
| 8 | Dispenser equips head; locator waypoint hidden while worn | No dispenser/equipment/locator systems | Consumer |
| 9 | `powered` bit toggles with no creeper animation | Power query exists; states/update wiring absent | XS after rows |
| 10 | Fluid break, explosion always-drop, piston/support rules | Shared loot/push/support channels incomplete; exact rows `[verify]` | Data/behaviour |
| 11 | Map colour, flammability, exact outline boxes, rotation offset | Not in dump or not yet verified | Data |

## 4. Dependency-ordered plan

1. **Shared geometry wave first.** Add multi-box and yaw-rotated box
   emission with cropped UVs in `zc-meshing`, and share outline
   extents with physics instead of duplicating tables. Heads are a
   clean proving case: one half-block box, 16 rotations, wall offset.
   Do not land heads before this; an unrotated head is fake parity.
2. **Entity-texture path.** Extend Faithful sparse clones with the
   six mob entity skins, crop head faces at pack-build time, and
   verify overlay inclusion per species. Player-head skin remains a
   separate owner decision and may split from the mob-head wave.
3. **Family descriptor and rows.** One `HEAD_SPECIES` table with key,
   face tiles, disguise mob, note sound, banner/firework data, and
   animated flag (false for creeper). Append 7 × 40 states and 7
   items; props 1.0/1.0, no harvest gate, self-drop, stack 64.
   Placement selects floor/wall from clicked face, quantizes yaw to
   rotation, supports sneak-place against heads, and mirrors
   `powered`. Pin tests for rotation boundaries, wall facing,
   support removal, fluid break, explosion drop, and piston rule once
   verified.
4. **Equipment + creeper AI.** Add helmet slot/worn rendering and a
   creeper entity whose detection query applies the worn-head `0.5×`
   modifier with sneak/invisibility composition. Add dispenser equip
   and locator hiding only with their owning systems.
5. **Survival source chain.** Creeper fuse/explosion, entity damage
   and kill attribution, lightning/charged state, then the Java
   one-random-head-per-charged-explosion rule across all eligible
   victims. The exploding charged creeper must not drop its own head.
6. **Consumers.** Note-block `creeper_primed` hiss after the audio
   licensing/engine decision; Creeper Charge Banner Pattern with
   banners/loom; creeper-face Firework Star with fireworks, gunpowder,
   and dyes.

`--` should be held until steps 1–3 are correct **and** the disguise
(step 4) and survival source (step 5) work end-to-end. If Marwan
decides creative-only trophy parity is enough for `--`, that is the
same open family-wide criteria question as the other heads; do not
decide it unilaterally. Note-block/banner/firework consumers can be
named deferrals only if that criteria decision explicitly allows it.

## 5. Owner questions

- Land all seven heads in one descriptor wave, or use creeper/zombie
  as a single proving row first? Recommendation: family wave, because
  marginal cost per head is mostly texture faces and descriptor data;
  player head may split out over skin/profile identity.
- Is a creative-only, correctly rotated head acceptable as a labelled
  interim before creeper AI/source exist? Recommendation: yes after
  geometry/texture, no before.
- Does `--` require disguise + survival source, or only model,
  placement, powered state, and consumers that already exist?
- Should banner/firework/note-block consumers block `--`, or are they
  acceptable named deferrals once the head itself is functional?

## 6. Uncertainties flagged, not invented

Exact floor/wall outline boxes; rotation zero/sign and boundary
rounding; ceiling-click result; support-float rule; piston push
reaction; map colour; flammability; overlay-layer inclusion in the
creeper model; explosion always-drop loot condition; custom-name
preservation; already-primed/target-locked creeper interaction with
the disguise; modifier composition order with sneaking/Invisibility;
and the precise random selection implementation for one head per
charged explosion. Each is marked `[verify]` inline and must be
checked against Mojang data/model or Wiki before coding.
