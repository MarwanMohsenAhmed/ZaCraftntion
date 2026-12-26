# Carved pumpkin — deep analysis

Block: `carved_pumpkin`. ZaCraftntion state **677** landed wave 26.
Dump-verified against minecraft-data 26.1 (block 296, states
7019–7022) and 1.21.11 (block 295, states 6818–6821): identical
rows. Partner analysis: `pumpkin.md` (plain pumpkin, state 676).

## 1. Minecraft spec

- **Four states:** `facing` ∈ {north, south, west, east}. The
  carved face texture appears on exactly the facing side;
  `pumpkin_side` on the other three, `pumpkin_top` top/bottom.
  Placement facing is toward the player (face looks at placer),
  the opposite convention of furnaces/pistons — clone trap.
- **Static row:** hardness 1.0, blast 1.0, axe-fastest, hand
  harvests (no gate), opacity/filterLight 15, emission 0,
  full-cube collision/targeting, stack 64, self-drop in every
  facing. Map colour COLOR_ORANGE (15). Sound wood type. Not
  flammable, not fuel. Push reaction normal (pistons move it
  intact; farm automation relies on this).
- **Only survival source is carving:** shears used on a placed
  plain pumpkin convert it to carved facing the player, drop 4
  pumpkin seeds, cost 1 shears durability. No crafting recipe
  produces carved pumpkin; no natural generation (patches and
  structure farms grow plain pumpkins only) [verify structure
  list]. Creative inventory / `/give` aside, uncarvable means
  unobtainable.
- **Jack o'lantern:** carved pumpkin + torch → jack o'lantern
  (shapeless), the lit facing variant (emission 15). One-way:
  jack o'lantern never converts back. Golem construction accepts
  either carved pumpkin or jack o'lantern as head.
- **Golem head:** iron golem (iron-block T: 2 vertical + 2 arms,
  head last on top centre) and snow golem (2 snow blocks column,
  head last) trigger only when the carved pumpkin / jack
  o'lantern is the **final** block placed; pattern blocks are
  consumed, golem spawns facing the pumpkin's facing [verify
  spawn facing]. Plain pumpkin never triggers. Dispenser-placed
  carved pumpkin also triggers [verify].
- **Helmet:** wearable in the helmet slot (equippable; enchant
  categories equippable + vanishing curse only — no Protection
  etc.). While worn: endermen do not aggro from eye contact
  (crosshair-on-head rule suppressed), and a pumpkin-blur overlay
  covers the screen in first person (toggleable only via
  resource pack / F1-style hide [verify]). No armour points.
  Dispenser can equip it onto a player/mob head slot.
- **Composter:** 65% [verify]; note-block instrument bass drum
  [verify]; endermen can pick up/place it; foxes can carry it.

## 2. ZaCraftntion today

- State 677 `opaque_cube("zc:carved_pumpkin", 1.0, ToolTag::Axe)`,
  props arm shared with plain pumpkin: blast 1.0, map 15,
  `SoundGroup::Wood`, no harvest gate — static row exact.
  Item row `block_item` exists, stack 64, self-drop default.
- **Visible defect (identity):** one state, no facing; tile arm
  returns the carved face tile (210) for **every** non-vertical
  direction — a four-faced pumpkin. Minecraft face is one side.
  Both Faithful packs carry `carved_pumpkin`, `pumpkin_side`,
  `pumpkin_top`; 0 new tiles needed for the fix.
- No shears item and no use-on-block seam, so carving is
  impossible and carved pumpkin is creative-only in Survival.
  No jack o'lantern block/recipe, no golem entities/construction,
  no armour/helmet slots, no enderman, no dispenser, no
  composter, no instrument field.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row | 1.0/1.0 axe, map 15, wood | exact | — |
| Facing | 4 states, face one side, toward placer | 1 state, face all 4 sides | High (visual) |
| Carving | shears on pumpkin → carved + 4 seeds | absent (no shears/seam) | High (only source) |
| Jack o'lantern | + torch, emission 15, facing | absent | Medium |
| Golem head | iron/snow construction, placed last | absent (no golems) | Medium |
| Helmet | enderman rule + overlay, dispenser equip | absent (no armour/enderman) | Low |
| Compost/instrument | 65% / bass drum [verify] | no fields | Low |

## 4. Plan (dependency order)

1. **Facing states (XS, do first, with pumpkin wave):** append 3
   states; 677 stays the default (declare which facing — north,
   matching dump defaultState order [verify mapping]); placement
   arm in zc-sim sets facing toward player from yaw (reuse piston
   facing helper, inverted); tile arm: face tile only when
   `dir == facing`, `pumpkin_side` on other sides, top/bottom
   unchanged. Pin test: exactly one face per state.
2. **Shears + use-on-block seam (shared):** shears item (2 iron
   ingots diagonal), general use dispatch; carve arm converts
   676 → carved facing player, drops 4 `zc:pumpkin_seeds`, 1
   durability, carve sound. Same seam unblocks Creative
   axe-strip, hoe tilling, door toggle, bed sleep.
3. **Jack o'lantern:** 4 facing states sharing the tile logic
   (face tile = `jack_o_lantern` Faithful texture, emission 15),
   shapeless recipe carved + torch. Land in the same facing
   wave so the descriptor covers both.
4. **Golems:** construction-pattern check at edit application
   (head-placed-last rule, pattern consumption, spawn intent to
   entities); pin negatives: plain pumpkin never triggers,
   head-first never triggers, wrong pattern consumes nothing.
5. **Helmet/enderman:** with armour slots + enderman AI; overlay
   is a viewer HUD element; dispenser equip with dispenser wave.

## 5. Architecture blockers

- Use-on-block seam is the single blocker for carving (shared,
  already specified in door/bed/furnace analyses); nothing
  pumpkin-specific.
- Facing placement context exists (pistons/command blocks);
  carved needs the toward-player inversion documented at the
  call site so it is not "fixed" later.
- Golem construction needs an edit-application pattern hook +
  entity spawn intent channel (behavior cannot spawn mobs today).

## 6. Owner questions / uncertainties

- `--` criteria: recommend held until facing + carving land;
  jack o'lantern/golem/helmet are consumers that can follow.
- [verify] default facing of state 677 mapping, golem spawn
  facing, dispenser-placed trigger, compost chance, instrument,
  overlay hide behaviour — against Wiki/decompiled before coding.
- Allocation: +3 states carved, +4 jack o'lantern, 0 new tiles
  carved (1 for jack face), 1 item (pumpkin seeds) with carving.
