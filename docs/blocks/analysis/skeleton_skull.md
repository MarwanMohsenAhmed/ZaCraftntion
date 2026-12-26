# Skeleton skull — deep analysis

Block: `minecraft:skeleton_skull` (+ wall form
`minecraft:skeleton_wall_skull`, a separate block id sharing one
item). ZaCraftntion: **absent entirely** — no state, item, tile,
or behaviour arm names it (`grep -i skull crates/` finds only
piston heads). Allocation needed, counts only, no ids claimed:
**32 floor states + 8 wall states / 1 item / 0 block tiles**
(the texture is an entity skin, not a block tile — see §2).
Family context: seven head kinds (skeleton, wither skeleton,
zombie, player, creeper, dragon, piglin), each floor+wall =
14 block ids, 40 states per kind, 280 states family-wide.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **Two blocks, one item.** Floor form: 26.1 block 453, states
  10915–10946; wall form: block 454, states 10947–10954.
  1.21.11 blocks 451/452, identical rows. Hardness **1.0**,
  blast resistance **1.0**, stack 64, `emitLight` 0,
  `filterLight` 0, self-drop from both forms (item 1234 in
  26.1). No tool is effective and there is no harvest gate —
  hand breaks it in 100 ticks (5 s), any tool the same
  `[verify tick count]`.
- **Floor states: `powered` (bool) × `rotation` (0–15)** = 32.
  Rotation is 16 yaw steps of 22.5°, set from the placer's yaw
  snapped to the nearest step, facing the placer. `powered`
  tracks redstone power and exists for the note-block
  interaction below; it changes nothing visually on its own.
- **Wall states: `facing` (N/S/W/E) × `powered`** = 8. Placed
  by clicking a vertical face; the skull hangs on that face,
  offset toward the wall. Floor vs wall is chosen by the
  clicked face: top face (or bottom face of the block above
  `[verify]`) → floor form with rotation; side face → wall
  form. It needs no support afterwards — break the wall and
  the skull floats (negative pinned: no support pop, unlike
  torches/plants).
- **Shape**: an 8×8×8 px cube (half block) centred on the cell
  for the floor form, sitting on the floor; wall form offset
  against the wall. Collision = outline = that box; it is not
  a full cube, does not occlude, `filterLight` 0. Map colour
  and note-block instrument of the skull itself `[verify]`
  against generator data; sound type is the dedicated
  skull/head type `[verify]`.
- **Wearable**: the item equips in the helmet slot (dump
  `enchantCategories: equippable, vanishing` — Curse of
  Vanishing applies, Protection does not). Wearing a skeleton
  skull halves the detection range of skeletons (and strays /
  bogged `[verify set]`) — the disguise mechanic shared by
  all mob heads. No armour points.
- **Note block**: a skull placed **on top of a note block**
  makes it play that mob's ambient sound (skeleton rattle)
  instead of the instrument note, when the note block is
  triggered by redstone. This is what `powered` on the skull
  is for — the skull records power so the note block can read
  the edge `[verify exact mechanism]`. Player heads play
  nothing (no mob sound); dragon head additionally animates
  its jaw when powered — skeleton jaw is static.
- **Wither construction (the famous consumer, but not this
  skull)**: three **wither skeleton** skulls on a soul
  sand/soil T summon the Wither. The plain skeleton skull
  does **not** substitute — pinned negative, the classic
  clone trap if the family shares one descriptor row carelessly.
  Soul sand (675) and soul soil (827) rows already exist.
- **Survival source**: a skeleton killed by a **charged
  creeper** explosion drops its skull (one head per explosion,
  even if several mobs die). No other survival route; no
  recipe. This makes the skull a trophy behind lightning +
  creeper + skeleton choreography.
- **Piston**: movable `[verify push reaction]`; breaking by
  piston/water/explosion drops the item (explosion always
  drops heads `[verify]`). Not flammable, not fuel, not a
  beacon base. Comparator reads nothing from it.

## 2. Current ZaCraftntion behaviour

- Nothing: no registry row, no item, no tile, no placement
  form selection, no helmet slot (no armour/equipment system
  at all), no skeleton mob (`EntityKind` is pig/zombie/
  villager), no creeper, no lightning, no note-block sound
  (note block 603 is an inert cube with no instrument field
  and no audio engine).
- **Texture problem**: skulls render from the mob's entity skin
  (`entity/skeleton/skeleton.png`, head region), not a block
  tile. The local Faithful sparse clones carry only
  `textures/block/` — no skull tile exists there to copy, and
  the block atlas has no entity-skin region. This is the same
  wall as banner sheets: the head family needs entity-texture
  rendering (a small box with per-face UV regions of a skin),
  which is the multi-box model wave plus a skin atlas.
  Stretching a face tile over an inset box would be exactly
  the candle/lever fake Marwan flagged.
- Placement seams missing: clicked-face form choice
  (floor rotation from placer yaw / wall facing) — `try_place`
  knows `hit.face` (log axis uses it) but has no yaw-snap
  rotation states anywhere; 16-step rotation is unique to
  heads (and signs/banners share the convention).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 32 floor + 8 wall | none | allocation |
| Hardness/blast | 1.0/1.0, no tool, no gate | — | row data |
| Shape | 8px cube, wall offset | — | multi-box + extents |
| Texture | entity skin head region | no skin atlas | renderer |
| Placement | clicked face + yaw snap | no form choice | sim seam |
| Wearable | helmet, disguise halves skeleton detection | no armour, no skeleton | equipment + mob |
| Note block | mob sound on trigger | inert note block, no audio | audio + instrument |
| Source | charged-creeper kill | no creeper/lightning | mobs + weather |
| Wither | wither skull only, plain never | no wither | pinned negative |

## 4. Dependency-ordered plan

1. **Family descriptor first**: one head table (kind, skin,
   mob-sound id, disguise target set, wither-eligible flag
   true only for wither skeleton) driving all 14 block ids —
   never per-kind code, and never let the plain skeleton row
   inherit wither eligibility.
2. **Rows + placement**: 40 states/kind, clicked-face form
   choice, yaw→rotation snap (shared with sign/banner
   convention), wall offset extents in both meshing/physics
   tables, float-after-support-break pinned by test.
3. **Skin rendering**: entity-skin atlas region + head box UV
   mapping in the multi-box model wave; Faithful entity
   textures need pulling into the clones (licence already
   covers the pack; only needed skins).
4. **Consumers in order**: helmet equip + disguise (needs
   armour slots + skeleton mob), note-block mob sound (needs
   audio engine + `powered` edge), charged-creeper source
   (needs creeper + lightning), wither summon (wither skull
   row + soul T pattern + boss entity).

## 5. Owner questions

- Land the creative-only row + placement before skin rendering
  (inset-box interim), or hold the whole head family for the
  multi-box/skin wave? Recommendation: hold rendering, land
  rows only if a wave needs the states allocated.
- `--` criteria: recommended after placement + skin model +
  wearable disguise + note-block sound; charged-creeper
  source as the survival condition. Uncertainties flagged
  `[verify]` inline, not guessed.
