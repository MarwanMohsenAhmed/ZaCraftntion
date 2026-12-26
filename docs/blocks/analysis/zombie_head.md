# Zombie Head — deep analysis

Status: studied 2026-12-26. `zombie_head` is absent from ZaCraftntion:
no states, no item, no tiles, no armour/equipment slot to wear it in,
no charged creeper to obtain it from. It is listed unstudied in
BLOCK-LIST next to its five siblings (`skeleton_skull`,
`wither_skeleton_skull`, `player_head`, `creeper_head`, `dragon_head`,
`piglin_head`, each with a `*_wall_*` variant). This document is
analysis only: it allocates no IDs, changes no code or BLOCK-LIST,
and does not claim the block is done (`--`). Landing the zombie head
alone needs **32 floor states + 8 wall states, 1 item, and a head
texture that does not exist in our Faithful packs**; the full family
is 7 heads × (32 + 8) = **280 states, 7 items**, sharing one
descriptor, one placement rule, and one model.

Target edition: **Java Edition**. Bedrock differences (if any) are out
of scope.

Sources used:

- Minecraft Wiki, "Zombie Head" / "Mob head"
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`/`items.json`, identical zombie-head rows)
- Faithful 32x/64x sparse clones (tile inventory — block textures
  only, see §1.3)
- Current ZaCraftntion code (`zc-registry`, `zc-meshing`,
  `zc-physics`, `zc-sim`, `zc-items`, `zc-entities`, `zc-behavior`)

## Verdict

The zombie head is a **rotatable trophy / disguise block**, not a
cube: it renders as an 8/16 head model (entity texture, not a block
tile), sits on the floor at 16 rotation steps or hangs on a wall as a
separate block, can be worn in the helmet slot to halve zombie
detection range, and plays zombie ambient sounds on a note block. Its
only survival source is a charged-creeper explosion killing a zombie.
Four systems it needs do not exist yet: (1) sub-box geometry with
**yaw rotation** in the mesher (today one axis-aligned `BoxExtents`
per state, no rotation at all — the lever/candle approximation class
Marwan flagged, worse here because 16 rotations are the identity),
(2) an entity-texture path into the tile atlas (our Faithful packs
carry only `textures/block/`; the zombie skin lives under
`textures/entity/zombie/` and was never cloned), (3) equipment slots
+ mob detection scaling (no armour exists; zombie chase is a flat
16-block constant), and (4) creepers, let alone charged ones (only
pig/zombie/villager exist). Landing an inert full cube with a
stretched green tile would fake parity in exactly the way already
rejected for candle/lever. The honest interim is: hold the row until
the multi-box/rotation geometry wave, then land the whole 7-head
family from one descriptor; the disguise and source can follow.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition zombie head |
|---|---|
| Floor block states | `powered` × `rotation` 0–15 = 32, default unpowered / rotation 0 `[verify default rotation]` |
| Wall block | `zombie_wall_head`: `facing` N/S/E/W × `powered` = 8 states; same item |
| Dump identity | 26.1 block 457, states 10995–11026 (wall 458, 11027–11034); 1.21.11 block 455, states 10793–10824 (wall 456) |
| Item form | Own item `zombie_head` (26.1 item 1237), stacks to 64, enchant categories equippable + vanishing |
| Hardness / blast resistance | 1.0 / 1.0 |
| Tool | None fastest (`material: default`, no `mineable/*` tag); hand harvests, no gate |
| Light | Emission 0, filtering 0, transparent (floor); wall variant dump says `transparent: false` but filtering still 0 |
| Collision / outline | 8×8×8 sixteenths centred horizontally, floor form resting on cell bottom (4–12 × 0–8 × 4–12) `[verify exact box]`; wall form offset against the wall, raised `[verify]` |
| Map colour | `[verify]` (not in dump; do not guess) |
| Sound | Dedicated skull/head sound type `[verify]` |
| Flammable | No `[verify]` |
| Fuel | Not fuel |
| Push reaction | Normal (piston-movable) `[verify]` |
| Waterloggable | No (no `waterlogged` property in dump) |
| Note-block instrument | Zombie ambient sounds when placed on a note block (mob-head rule since 1.19) |
| Support | None required: floats if the block below/behind is removed (no pop) `[verify]` |

All seven heads share this row shape exactly (dump-verified: same
hardness/blast/states for skeleton, wither skeleton, player, zombie,
creeper, dragon, piglin). The differences are texture, source, and
two behaviours: dragon head jaw flaps and piglin head ears flap when
`powered`; zombie head's `powered` bit has **no visible effect** — it
exists because the family shares the property, and it still toggles
with redstone. Do not invent a zombie animation, and do not drop the
bit either (state parity, observer/comparator-visible).

### 1.2 Placement and rotation

- Clicking the **top face** of a block (or placing against a floor)
  gives the floor form; `rotation` is quantized from the placer's yaw
  into 16 steps of 22.5°, head facing the player (rotation 0 = facing
  south `[verify sign/offset against Mojang placement code]`).
- Clicking a **side face** gives the wall form, `facing` pointing
  away from the wall (toward the player).
- Clicking the bottom face (ceiling) also yields the floor form in
  the cell below the ceiling `[verify]`; there is no ceiling-hung
  form.
- Breaking either form drops the one item; piston push/pull moves it
  normally and preserves rotation `[verify]`.
- No support check on neighbour update: removing the floor/wall
  leaves it floating (unlike torch/ladder pop rules).

### 1.3 Model and texture — the real blocker

The head is not textured from `textures/block/`. It uses the zombie
entity skin (`textures/entity/zombie/zombie.png`, 64×64 layout) and
the standard head model: an 8×8×8 box whose six faces are cropped
from the skin's head region (front/back/left/right/top/bottom at
fixed UV offsets), plus a slightly larger "hat" overlay layer in the
entity model `[verify whether block rendering includes the overlay
layer for zombie — zombie skin hat region is mostly transparent]`.
Our Faithful sparse clones contain only `assets/minecraft/textures/block/`
(verified: `find faithful-ref -iname "*zombie*"` returns nothing, and
the bundled packs' 433 tiles contain no head/skull tile). So the
usual cubes2.py route cannot work: there is no tile to copy. Options,
in order of honesty:

1. Extend the sparse clone to `textures/entity/` for the six mob
   skins (zombie, skeleton, wither skeleton, creeper, dragon,
   piglin) and crop the six head faces per head into atlas tiles at
   pack-build time. Faithful license/credit rules already in place
   cover this; only needed faces are bundled. Player head needs a
   default skin decision (Steve/Alex/custom) — owner question.
2. One atlas tile per face (6 tiles/head, 42 family) with the mesher
   rotating the box geometry by `rotation × 22.5°`. This needs
   rotated-vertex emission in `zc-meshing`, which does not exist:
   today `non_full_extents` returns one axis-aligned box and
   `adjust_uv` only crops. A 22.5°-rotated head cannot be faked with
   extents.
3. Rejected: axis-aligned 8/16 inset box with one stretched tile —
   the exact defect class Marwan called out on lever/candle, and it
   would also erase the 16-rotation identity (12 of 16 rotations
   would render identically wrong).

Physics/raycast outline is the axis-aligned 8/16 box regardless of
rotation (Minecraft outline does not rotate with the model for
intermediate steps `[verify]`), so collision can land before the
rotated renderer; but shipping collision-correct/render-wrong is a
labelled interim, not parity.

### 1.4 Wearing it — disguise identity

- Equippable in the helmet slot (dump: `equippable` category), gives
  **no armour points**.
- While worn, zombies' detection/follow range against the wearer is
  **halved** (family rule: each head halves its own mob's detection;
  zombie head → zombies). It does not make the player invisible,
  does not stop already-aggroed zombies `[verify]`, and does not
  affect other mobs.
- Enchantable with Curse of Binding/Vanishing only (`vanishing`
  category in dump); dispenser can equip it onto a player/mob head
  `[verify]`.

ZaCraftntion has no equipment slots, no armour, and zombie detection
is `ZOMBIE_CHASE_RANGE = 16.0` flat in `zc-entities` with a height
band check — there is no per-target detection multiplier to hook.
The disguise needs: helmet slot in inventory/player state, worn-item
rendering (placeholder-box mobs and no player model today), and a
detection-range query that consults the target's worn head. That is
an armour-system wave, not a head wave; record the 0.5× constant now
so it is not reinvented later.

### 1.5 Survival source — charged creeper

- A **charged creeper** (creeper struck by lightning) explosion that
  kills a zombie drops one zombie head. One explosion drops **at
  most one head total**, even if several eligible mobs die
  (first/only-one rule `[verify exact selection]`).
- No crafting recipe, no loot-table source, no structure loot
  `[verify ancient-city/trial-chamber chests do not contain it]`.
- Zombie villagers, husks, drowned do not drop zombie heads
  `[verify]`; only the plain zombie.

ZaCraftntion has no creeper at all (`EntityKind::from_key("zc:creeper")`
is asserted `None` in entity tests), no lightning/weather, no mob
explosion (TNT explosion in `zc-behavior::tnt` is block-only, radius
4, no entity damage), and behaviour cannot see entities. The source
chain is therefore: creeper mob → explosion entity damage → charged
state (lightning) → one-head drop rule. Until then the head is
creative-only, and that must be labelled, not papered over with a
fake recipe.

### 1.6 Note block

A head placed on top of a note block makes it play that mob's ambient
sounds instead of an instrument note (zombie groans for zombie head).
ZaCraftntion's note block is a single inert state (603) with no
`instrument` field and no audio; Mojang mob sounds must not be
bundled (same licensing line as note-block samples). Record as a
consumer of the audio/instrument decision, not a head-wave item.

## 2. Current ZaCraftntion behaviour

- Absent entirely: `grep -ri "zombie_head|skull" crates/` returns
  nothing; only BLOCK-LIST lines 472–484 name the family, all
  unstudied, none marked.
- Registry is at 874+ states with append-only IDs; no head states,
  items, or tiles allocated. Bundled Faithful packs have 433 tiles,
  none head-related; sparse clones have no `entity/` textures.
- Placement (`zc-sim::interaction::try_place`) knows `hit.face`
  (log axis uses it) and player yaw exists (`PlayerState.yaw`,
  `look_direction()`), but orientation derivation is dominant-axis
  6-way facing for pistons/command blocks only — no 16-step yaw
  quantization, no floor-vs-wall form selection by clicked face.
- Meshing emits axis-aligned boxes only (`non_full_extents`,
  duplicated table in physics); no rotated geometry, no per-face
  cropped entity-skin UVs.
- Redstone `powered` mirroring exists for command blocks/lamps
  (`is_lamp_powered`, delay-1 schedule), so the powered bit itself
  is cheap once states exist; the immediate-update seam question is
  shared with note block/copper bulb (a head's powered bit is
  observer-visible, timing matters only for that).
- Zombie mob exists (chase 16, attack 1.6, damage 3) but no creeper,
  no equipment, no detection multiplier, no entity-damage explosion.

## 3. Gap table

| # | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| 1 | 32 floor + 8 wall states, 16-step rotation | Absent; no yaw quantization, no wall/floor form pick | Identity |
| 2 | 8/16 head model, entity-skin face crops, rotated rendering | No entity textures cloned; mesher axis-aligned only | Identity (visual) |
| 3 | Wearable, halves zombie detection | No equipment slots/armour; flat 16-block chase | Identity |
| 4 | Charged-creeper kill drops head (max 1/explosion) | No creeper/lightning/entity explosion damage | Source |
| 5 | Note block plays zombie ambient | Note block inert, no instrument field/audio | Consumer |
| 6 | `powered` bit toggles (no visual for zombie) | Cheap via existing lamp-power query once states land | XS |
| 7 | Floats without support, piston-movable, self-drop, stack 64 | Default behaviours already match once row exists | XS |
| 8 | Map colour / sound type / exact outline boxes | Unknown — flagged `[verify]`, not guessed | Data |

## 4. Dependency-ordered plan

1. **Geometry wave first (shared):** multi-box + yaw-rotated box
   emission in `zc-meshing` with cropped UVs, outline extents shared
   with physics (kills the duplicated-table drift). Heads are the
   cleanest rotation proving case (one box, 16 steps); stairs/door/
   lever/candle ride the same wave. Do not land heads before this —
   an unrotated head is fake parity.
2. **Texture path:** extend Faithful sparse clones with
   `textures/entity/` for the six mob skins; pack-build crops head
   faces (6 tiles/head). Player-head skin choice is an owner
   decision. Verify overlay-layer inclusion per mob.
3. **Family descriptor + rows:** one `HEAD_SPECIES` table (key,
   tiles, mob kind for disguise/note sound, animated-when-powered
   flag for dragon/piglin), 7 × 40 states appended, 7 items,
   props 1.0/1.0 no gate, self-drop. Placement: clicked-face form
   selection + yaw→rotation quantization in `try_place`; powered
   mirroring via existing power query. Pin tests: rotation mapping
   at 8 compass points + boundaries, wall facing, float-no-pop,
   piston preserves rotation.
4. **Equipment wave:** helmet slot, worn rendering, detection
   multiplier query (0.5× own-mob) in `zc-entities`; zombie head
   becomes functional disguise. Curse of Binding/Vanishing wait on
   enchantments.
5. **Source chain:** creeper mob + explosion entity damage +
   lightning/charged state + one-head-per-explosion drop rule.
   Until this lands, heads are creative-only and labelled as such.
6. **Note-block consumer:** after instrument field + audio licensing
   decision; mob ambient sounds are original/licensed only, never
   Mojang samples.

`--` recommended only after steps 1–3 (correct model/rotation/wall
form) **and** at least one of disguise (4) or source (5) lands;
creative-only rotated trophy alone is a labelled interim. Whether
`--` requires both is the same open owner question as other
creative-only families — do not decide unilaterally.

## 5. Owner questions

- Land the whole 7-head family in the geometry wave, or zombie head
  alone as proving case? (Recommended: family — one descriptor,
  marginal cost per head is tiles only; player head may split out
  over the skin decision.)
- Player head texture: Steve, Alex, Marwan's skin, or hold player
  head out of the family wave?
- `--` criteria for creative-only trophy blocks (shared question):
  model+placement enough, or disguise/source required?
- Interim axis-aligned head before the geometry wave: recommended
  **no** (rejected approximation class), confirm.

## 6. Uncertainties flagged, not invented

Exact outline boxes (floor/wall), default rotation value, rotation
sign/offset vs yaw, ceiling-click form, hat-overlay inclusion,
map colour, sound type, flammability, push reaction, support-float
rule, one-head selection rule, husk/drowned/villager exclusions,
structure-loot absence, dispenser-equip behaviour, already-aggroed
zombie behaviour under disguise. Each is marked `[verify]` inline
and must be checked against Mojang model/data or Wiki before coding.
