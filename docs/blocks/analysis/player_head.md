# player_head — deep analysis and exact-parity plan

Status: studied; **absent entirely** — no states, item, tiles, or
behaviour (`grep -rn player_head crates/` is empty; only the
BLOCK-LIST rows exist). Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data dumps 26.1 + 1.21.11 (local,
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Head" /
"Player Head" from knowledge with uncertainties flagged
`[verify]`, and the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

**The cube row is trivial; the identity is a skin-profile data
carrier.** Minecraft's player head is 32 floor states
(`powered` × `rotation` 0–15) plus 8 wall states in the sibling
block `player_wall_head`, hardness/blast 1.0/1.0, no tool gate,
self-drop, stack 64. But what makes it a *player* head is the
profile stored in its block entity and on its item stack: whose
skin it renders, whose name it shows ("<name>'s Head"), and
whether a note block underneath plays a custom sound. Landing a
Steve-textured inset cube without the profile payload would be
fake parity of exactly the class already rejected for
banner/shulker — and worse, it would silently destroy identity:
two different players' heads would stack and merge by item id.
The honest landing order is therefore: head-family geometry +
rotation placement first (shared by all 7 head types), profile
payload with the per-stack data wall, survival source
(charged-creeper kill) last. It must not earn `--` until a
placed head renders its owner's skin, survives break/re-place
with identity intact, and can be obtained in Survival.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value |
|---|---|
| Identifier | `minecraft:player_head` block + item, stack 64; wall form `minecraft:player_wall_head` (no separate item) |
| Block states | **32** = `powered` (bool) × `rotation` (0–15); wall sibling **8** = `facing` (4) × `powered` |
| Default state | `powered=false, rotation=0` (dump defaultState 11051 in 26.1) |
| Hardness / blast | 1.0 / 1.0 (dump-verified 26.1 block 459, 1.21.11 block 457, identical) |
| Tool | `material: default` — no `mineable/*` tag; hand harvests, no tool is faster `[verify]` |
| Light | emission 0, `filterLight` 0 (transparent; does not block light) |
| Shape | 8×8×8 px cube centred on the floor (4,0,4)–(12,8,12) `[verify extents]`; wall form offset against the supporting face |
| Collision | same 8px box; not a full cube, not spawnable on top, not a redstone conductor `[verify]` |
| Drop | itself, **with profile preserved**; Silk Touch/Fortune irrelevant |
| Item form | wearable in the helmet slot (dump `enchantCategories: [equippable, vanishing]`); no armour value |
| Map colour / sound | `[verify]` — do not guess from the stone/wood analogy |
| Flammable / fuel | no / no `[verify]` |
| Renewable | yes, via charged-creeper kills (below) |

Family context (all dump-verified, same 1.0/1.0 row): skeleton,
wither skeleton, zombie, creeper, dragon, piglin heads/skulls,
each 32 floor + 8 wall states = **14 blocks, 280 states, 7
items** for the family. Player head is the only one whose
texture is data-driven; the other six have fixed entity skins.
Any implementation should be one descriptor table over the
seven kinds, never seven hand-written arms.

### 1.2 Placement and rotation

- Clicking a **top face** places the floor form; `rotation` is
  derived from the placer's yaw in 16 steps of 22.5°, so the
  head faces the placer `[verify rounding/offset convention]`.
- Clicking a **side face** places `player_wall_head` with
  `facing` pointing away from the support wall.
- Clicking a bottom face / ceiling: cannot place `[verify]`.
- Support: floor form needs a sturdy top face below, wall form
  a sturdy side face; removing support pops the head as an item
  (profile preserved). Exact sturdy-face predicate is the
  shared one stairs/rails/torches wait on.
- `powered` mirrors redstone power at the head's cell. For
  player/zombie/skeleton/creeper/wither heads it has no visible
  effect of its own; it exists for the note-block interaction
  and because dragon head (jaw flap) and piglin head (ear flap)
  animate when powered `[verify]`. Do not drop the property as
  "unused" — state parity and note-block behaviour read it.

### 1.3 The profile payload (the identity)

- The block entity (`SkullBlockEntity`) stores a game profile:
  UUID + name + skin texture property. The item stack carries
  the same profile as a data component; placing transfers
  item → BE, breaking transfers BE → dropped item. Identity
  must round-trip losslessly, including through save/load,
  hoppers, and container storage.
- A head with no profile renders the default Steve skin and is
  named "Player Head"; with a profile it renders that player's
  skin (including the hat/overlay layer) and is named
  "<name>'s Head" `[verify exact name format/localisation]`.
- `/give @p minecraft:player_head[profile="Name"]` and
  head-database style texture-value profiles are the Creative
  source; arbitrary base64 texture profiles (custom decorative
  heads) must work, not only real accounts `[verify component
  syntax per version]`.
- Skin resolution in real Minecraft involves Mojang session
  servers. ZaCraftntion is offline/single-player: the profile
  must therefore carry the texture itself (or a local reference)
  rather than a name to resolve online. This is an architecture
  decision, not a detail — see §5.
- Note block: a player head **on top of** a note block sets its
  instrument to `custom_head`; mob heads play that mob's ambient
  sound, and a player head can carry a custom note-block sound
  in its profile `[verify]`. This couples heads to the
  note-block `instrument` field that does not exist yet
  (`docs/blocks/analysis/note_block.md`).

### 1.4 Obtaining in Survival

- A player killed by a **charged creeper** explosion drops their
  own head (profile = the victim). One charged-creeper explosion
  drops at most one head total, even if it kills several
  players/mobs `[verify cap rule]`.
- The same mechanic drops skeleton/zombie/creeper/wither
  skeleton/piglin heads from those mobs; dragon head comes from
  end-city ships instead. No crafting recipe, no villager trade
  `[verify]`.
- Wearing a mob head halves that mob's detection range for the
  wearer; wearing a player head gives no such effect `[verify]`
  — pinned so the family descriptor does not clone the disguise
  rule onto player heads.

### 1.5 Rendering

- The model is an 8px cube textured from the **entity skin
  layout** (head + hat layer regions of a 64×64 skin), not from
  a block tile. There is no `player_head.png` block texture in
  Faithful (verified: block texture dir has only bed-head tiles;
  the sparse clones carry no `entity/` tree at all), so the
  usual "copy the Faithful tile" step does not exist here.
  Default Steve/Alex skins and the six mob skins are Mojang
  assets — licensing decision required before bundling, same
  class as note-block samples (must not bundle Mojang audio).
- Rotation is a true model rotation in 22.5° steps, not UV
  rotation; the mesher currently has neither.

## 2. Current ZaCraftntion behaviour

- **Absent.** No `zc:player_head` state, item, tile, props arm,
  loot arm, recipe, or behaviour. The whole 14-block family is
  absent; BLOCK-LIST lines 472–483 are unmarked.
- `ItemStack` is `{item, count, damage}`
  (`crates/zc-items/src/lib.rs:725`) — no per-stack payload, so
  a profile cannot be represented, and two different heads
  would merge. This is the shared banner/shulker/enchant wall.
- No block-entity store exists (chest/furnace/dispenser/sign all
  wait on it), so a placed head has nowhere to keep a profile,
  and save v1 has no per-position data section.
- Placement (`crates/zc-sim/src/interaction.rs:70`
  `try_place`) knows `hit.face` (log axis uses it) but has no
  placer-yaw → 16-step rotation, no floor/wall form selection,
  no sturdy-face support gate, and no support-pop with loot.
  The lever toggle is still hard-coded there; there is no
  use-on-block seam.
- Meshing has single-box `NonFull` extents (duplicated,
  drifting tables) with stretched UVs — the lever/candle
  approximation class. An 8px head with skin-layout UVs rotated
  in 22.5° steps needs the multi-box/custom-model wave plus a
  skin-UV mode; physics extents must move in lockstep.
- No armour/equipment slots, so "wearable in helmet slot" is
  inexpressible; no creeper entity at all
  (`EntityKind::from_key("zc:creeper") == None`, pinned in
  `crates/zc-entities/tests/entities_tests.rs:1370`), let alone
  charged state, lightning, or explosion-kill attribution.
- No `instrument` field on `BlockProps`, so the note-block
  `custom_head` interaction has no home (shared with all heads).

## 3. Gap table

| # | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| 1 | Profile in BE + item, identity round-trips | No BE store, no per-stack payload; heads would merge and lose identity | **Identity** |
| 2 | Skin-layout rendering incl. hat layer, per-profile texture | No skin UV mode, no entity textures in packs, licensing undecided | **Identity** |
| 3 | 32 floor + 8 wall states, 16-step yaw rotation | Absent; no yaw→rotation placement, no floor/wall selection | High |
| 4 | 8px centred box, wall offset, sturdy support + pop | Single-box extents, no sturdy-face predicate | High |
| 5 | Charged-creeper kill drops victim's head (1 per explosion) | No creeper, no charged state, no kill attribution | High (survival source) |
| 6 | `powered` mirrors redstone; note-block `custom_head` | No powered tracking for heads; no `instrument` field | Medium |
| 7 | Wearable helmet, no armour, no disguise effect | No equipment slots | Medium |
| 8 | Name "<name>'s Head" from profile | No per-stack name/payload | Medium |
| 9 | Static row 1.0/1.0, hand harvest, self-drop, stack 64 | Absent but trivial once family descriptor lands | Low |

## 4. Dependency-ordered plan

1. **Family descriptor + rows (XS–S, registry):** one
   `HEAD_KINDS` table (7 kinds × floor/wall), allocate 280
   states / 7 items append-only, props 1.0/1.0, no tool gate,
   `filterLight` 0, self-drop. Decide now whether `powered` is
   allocated in state ids (it must be — append-only is one-way).
   Pin tests: state counts, default state, drop keys resolve.
2. **Geometry (M, meshing+physics):** 8px box extents in both
   tables in lockstep, wall-form offset, model rotation in
   22.5° steps, skin-layout UV mapping (head + hat regions).
   Proving case for rotated custom models alongside lever.
   Default-skin texture source is an owner/licensing call (§5);
   a labelled placeholder skin is acceptable interim, a
   stretched block tile is not.
3. **Placement (S, sim):** top-face → floor form with
   yaw-derived rotation; side-face → wall form; sturdy-face
   support gate + pop-with-loot via the immediate-update seam.
   Acceptance: place at 16 yaws, assert rotation values;
   break support, assert item drop.
4. **Profile payload (L, items+save+BE):** per-stack payload
   field (shared wall), BE-lite store + save v2 section,
   item↔BE transfer on place/break, merge rule (heads merge
   only if profiles identical), name rendering. Offline texture
   carriage decision (§5) lands here. Acceptance: two distinct
   profiles placed, broken, re-placed, saved, loaded — skins
   and names intact, stacks never merge across profiles.
5. **Powered + note block (S, behavior):** `powered` tracks
   neighbour signal; note block below reads head kind →
   instrument (`custom_head` + optional profile sound).
   Depends on the note-block wave's `instrument` field.
6. **Survival source (L, entities):** creeper + charged state
   (lightning), explosion kill attribution, one-head-per-
   explosion cap, victim profile capture. Until then the head
   is Creative/`/give`-only and must be labelled as such.
7. **Equipment (M, sim/ui):** helmet slot, render worn head,
   disguise rule for mob heads only (player head explicitly
   excluded), enchant categories equippable/vanishing when
   enchanting lands.

## 5. Owner questions

- **Offline skin carriage:** embed the skin texture in the
  profile payload (self-contained, larger saves), reference a
  local skin file by name, or default-skin-only until
  multiplayer exists? Recommendation: embed texture bytes in
  the payload — it is the only option where custom decorative
  heads work offline, and it matches how texture-value profiles
  already behave in Minecraft.
- **Default/mob skin licensing:** bundle Mojang Steve/mob skins,
  draw originals, or require user-supplied skins? Faithful has
  no head tiles to copy, so this cannot ride the texture-pack
  route. Recommendation: original placeholder skins in the
  Faithful style, clearly credited, never Mojang files.
- **Landing order:** family rows + geometry now (Creative-only,
  default skin) vs hold until profile payload lands.
  Recommendation: rows + geometry now *only if* state allocation
  already includes `powered`/`rotation`/`facing` exactly as
  Minecraft, so no re-allocation is needed later; identity
  features stay labelled absent, not faked.
- **`--` criteria:** recommended after profile round-trip +
  skin rendering + charged-creeper source; geometry-only or
  Creative-only landing does not earn it.

## 6. Uncertainties

Flagged `[verify]` inline rather than guessed: exact shape
extents and wall offset, rotation rounding convention, map
colour, sound type, flammability, conductor/spawnable status,
name format, profile component syntax, custom note-block sound
in profile, one-head-per-explosion cap, disguise percentages.
Dump-verified facts (state counts/properties, hardness/blast,
filterLight, stack, drop, enchant categories, family table)
are identical in 26.1 and 1.21.11.
