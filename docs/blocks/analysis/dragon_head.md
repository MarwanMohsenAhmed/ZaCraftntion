# dragon_head — deep analysis and exact-parity plan

Status: absent entirely (no state, item, tile, or behaviour; only
the BLOCK-LIST entries `dragon_head` + `dragon_wall_head`, both
unmarked). Java target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Dragon Head" / "Head" (accessed 2026-12-26), current code
cited inline.

## 0. Verdict

Absent, and it is the animated member of a 7-head family, not a
cube. Dump-verified identical in both versions (26.1 block 463,
states 11115–11146; 1.21.11 block 461, states 10913–10944):
**32 states** (`powered` × `rotation` 0–15) plus sibling
`dragon_wall_head` (26.1 block 464) with **8 states**
(`facing` N/S/W/E × `powered`), hardness/blast 1.0/1.0, stack
64, self-drop. Its identity is threefold and none of it exists
here: (1) a custom multi-box dragon-head model whose **jaw
opens and closes twice per second while redstone-powered**
(and while worn by a horizontally moving wearer), (2) a
wearable helmet item, and (3) a note-block instrument
(ender-dragon roar) when placed above a note block. It is also
the only mob head with **no charged-creeper source** — survival
supply is exactly one per End ship bow, and there is no End,
no End city/ship, and no structure system. Landing an inert
cube with a stretched tile would fake parity in exactly the
class Marwan flagged for candle/lever.

Family context: all 7 heads share the same state schema
(skeleton/wither/zombie/player/creeper/dragon/piglin, each
32 floor + 8 wall = 40 states, 280 family-wide, dump-verified
26.1 blocks 453–466). Dragon + piglin are the two animated
ones. This block should land as one descriptor-driven head
family, not a one-off.

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | 32 floor (`powered` bool × `rotation` 0–15) + 8 wall (`facing` × `powered`); one item serves both forms |
| Hardness/blast | 1.0 / 1.0 |
| Tool | none accelerates breaking (no assigned tool, MC-192905); 1.5 s by hand or any tool; always drops itself |
| Drops | itself, incl. always on explosion (no decay loss) |
| Emission | 0 |
| Light blocking | filterLight 0, transparent class |
| Map colour | **0 NONE** |
| Sound | stone sound type (Wiki Java table) |
| Flammable | no; does not catch fire from lava |
| Waterloggable | **no in Java** (Bedrock yes — clone trap, do not copy) |
| Placement | on top of a block: 16 rotations from placer yaw (sign-like); on a side face: wall form, 4 facings; sneak-click places on top of / beside another head |
| Powered animation | while `powered`, jaw opens/closes **2×/s**; jaw phase freezes at the moment power is removed [verify exact phase behaviour]; same animation while worn by a horizontally moving player/zombie/skeleton/armour stand (not with `NoGravity`) |
| Worn | helmet slot, overlays skin second layer; **no** mob-detection reduction (unlike skeleton/zombie/creeper/piglin heads at 50%); wearer hidden on locator map/bar |
| Note block | placed **above** a note block → plays ender-dragon `ambient` (roar, `block.note_block.imitate.ender_dragon`); block below the note block is irrelevant |
| Piston | push reaction Destroy: pushed → destroyed-as-item; sticky piston cannot pull it |
| Dispenser | can equip onto player/mob/armour stand with empty helmet slot in the faced cell |
| Firework star | ingredient (head + gunpowder + dye → creeper-shape star) |
| Enchantments | Curse of Binding / Vanishing only, anvil-only |
| Rarity | epic item tier |
| Source | **only** the bow of End ships in End cities, one per ship; not renewable, no charged-creeper drop (unique among survival heads), no recipe |
| Model | custom entity-style model (skull + jaw + horns as separate boxes, jaw pivots), textured from the ender-dragon entity texture, not a block tile; outline/collision extents [verify against Mojang model — do not guess] |

Negatives to pin: not waterloggable (Java), no detection-range
reduction when worn, no recipe, no creeper-kill drop, emits no
redstone power, not a beacon base, not fuel.

## 2. Current ZaCraftntion

- No `zc:dragon_head` anywhere in `crates/` (grep 2026-12-26);
  no head/skull of any species exists yet — this analysis is
  the family's first.
- **No texture available**: Faithful sparse clones
  (`~/workspace/faithful-ref/f32|f64`) contain only
  `textures/block/`; the head model is textured from the
  entity texture sheet, which is not in either clone and not
  in the bundled packs (tiles are block-face tiles,
  `BUILTIN_TILE_COUNT` atlas). Sourcing the Faithful entity
  texture + licence check is a prerequisite, not a copy step.
- Meshing is single-box: `non_full_extents` in
  `crates/zc-meshing/src/mesher.rs` returns one `BoxExtents`
  per state (torch/lantern/lever/carpet/farmland/wire, else an
  8/16 fallback cube) with stretched-tile UVs. No multi-box
  model, no per-box UV regions, no rotation of geometry
  (16 yaw steps), no animated sub-part (jaw). Physics extents
  are a duplicated table that must move in lockstep.
- Placement: `try_place` in `crates/zc-sim/src/interaction.rs`
  orients command blocks/pistons from look and logs from
  `hit.face`, so yaw-quantised rotation (16 steps) and
  clicked-face wall/floor form selection are expressible
  patterns — but neither exists for heads, and there is no
  sneak-bypass for placing against another head (lever toggle
  is still hard-coded in `try_place`).
- Redstone: behaviour has wire/lever/torch/lamp/piston/
  command-block arms and schedule-only `neighbor_changed`;
  nothing maintains a `powered` bit on a passive block or
  drives a client-side animation phase. The jaw animation is
  render-time state keyed off `powered` + time — no animated
  block model exists anywhere yet.
- Note block is one inert state (603) with no `instrument`
  field, no powered edge, no audio — the roar consumer has
  nowhere to hang (shared with every head + note-block wave).
- No armour/equipment slots, no helmet rendering, no
  dispenser, no firework stars, no anvil/enchantments, no
  locator map/bar.
- No End dimension, End city/ship structures, or structure
  system at all — survival source absent; creative-only until
  the End wave. Piston `PushReaction::Destroy` schema exists,
  but the piston pop path currently drops nothing (melon/
  dragon-egg gap), so even the destroy-as-item rule would
  silently eat the head today.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent entirely (40 states/item) | H | head-family descriptor wave |
| 2 | Multi-box model + jaw animation + 16-yaw geometry rotation | H | custom-model system (candle/lever/stairs class) + animated sub-part |
| 3 | Entity texture not in Faithful clones/packs | H | fetch Faithful entity sheet, licence/credit check |
| 4 | `powered` maintenance + jaw phase (freeze on unpower) | M | neighbour-update seam + render animation clock |
| 5 | Floor/wall form + rotation placement, sneak-place on heads | M | placement-context work in sim (patterns exist) |
| 6 | Worn helmet (slot, render, movement animation, locator hiding) | M | armour/equipment system |
| 7 | Note-block roar instrument | M | note-block wave (instrument field + audio licensing; Mojang samples must not be bundled) |
| 8 | Survival source (End ship bow, one per ship) | M | End dimension + structures |
| 9 | Piston destroy drops nothing today | M | shared loot-roll channel |
| 10 | Dispenser equip, firework-star recipe, anvil curses, epic rarity | L | dispenser / fireworks / enchanting / item-rarity field |

## 4. Plan (dependency-ordered)

1. **Family descriptor first**: one head table (7 species ×
   floor/wall, animated flag dragon/piglin, note instrument,
   detection-reduction species set with dragon explicitly
   excluded) so 280 states land as data, not 14 code paths.
   Dragon rows: 40 states, 1 item, hardness/blast 1.0,
   opacity 0, map 0, stone sound, push Destroy, self-drop,
   no tool gate, not waterloggable. Pin tests per value.
2. **Texture**: pull the Faithful ender-dragon entity texture
   into both packs under the existing Faithful licence/credit
   rules; decide atlas home (entity sheet vs block atlas —
   UV regions, not a face tile).
3. **Model**: exact multi-box skull/jaw/horns with cropped
   UVs and jaw pivot, geometry rotated by `rotation`/wall
   `facing`; extents `[verify]` from Mojang model, shared by
   meshing + physics + raycast. No stretched-tile interim —
   that is the approximation class already rejected.
4. **Placement**: top face → floor form, rotation =
   quantised placer yaw (16 steps, sign convention);
   side face → wall form facing outward; sneak-bypass so
   heads can be placed against heads. Support-loss behaviour
   [verify: heads float vs pop] before pinning.
5. **Powered jaw**: neighbour updates maintain `powered`;
   renderer animates jaw at 2 Hz while powered, phase
   freezing on unpower [verify]; worn-by-moving-wearer uses
   the same animation driver.
6. **Consumers as their systems land**: helmet slot +
   locator hiding with armour; roar with note-block wave
   (original/licensed audio only); dispenser equip;
   firework-star recipe; anvil curses; epic rarity.
7. **Source**: End wave — one head on each End ship bow,
   facing forward; no other survival route, ever.

## 5. Owner questions

- Land the whole 7-head family in one descriptor wave
  (280 states) or dragon first as the animated proving case?
  Recommend family data + dragon/piglin animation together,
  since the schema is identical and per-head waves would
  re-litigate placement five times.
- Hold the block until the multi-box model system exists, or
  land rows creative-only with no model (invisible/placeholder)?
  Recommend hold — a stretched-tile head is the exact fake
  parity flagged for candle/lever.
- `--` criteria: recommend after model + placement rotation +
  powered jaw + piston-drop pass tests; worn/note-block/End
  source as named deferrals, unless owner wants the full
  survival loop.
