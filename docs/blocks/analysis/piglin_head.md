# piglin_head — deep analysis and exact-parity plan

Status: absent entirely (no state, item, tile, or behaviour; only
the BLOCK-LIST entries `piglin_head` + `piglin_wall_head`, both
unmarked). Java target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Piglin Head" / "Head" (accessed 2026-12-26), current code
cited inline.

## 0. Verdict

Absent, and it is the second animated member of the 7-head
family, not a cube. Dump-verified identical in both versions
(26.1 block 465, states 11155–11186; 1.21.11 block 463, states
10953–10984): **32 states** (`powered` × `rotation` 0–15) plus
sibling `piglin_wall_head` (26.1 block 466) with **8 states**
(`facing` N/S/W/E × `powered`), hardness/blast 1.0/1.0, stack
64, self-drop. Its identity is fourfold and none of it exists
here: (1) a custom multi-box piglin-head model whose **ears
flap asymmetrically while redstone-powered** — right ear
2×/s, left ear 2.5×/s (and the same while worn by a
horizontally moving wearer), (2) a wearable helmet that
**halves piglin and piglin-brute detection range**, (3) a
note-block instrument (piglin snort), and (4) a survival
source that is exclusively a **charged-creeper explosion
kill of a piglin** — no piglin, no creeper, no lightning, and
no Nether exist yet. Landing an inert cube with a stretched
tile would fake parity in exactly the class Marwan flagged
for candle/lever.

Family context: all 7 heads share the same state schema
(skeleton/wither/zombie/player/creeper/dragon/piglin, each
32 floor + 8 wall = 40 states, 280 family-wide, dump-verified
26.1 blocks 453–466). Dragon (jaw) + piglin (ears) are the
two animated ones; piglin is the only one whose animation is
asymmetric between its two moving parts, so a single shared
"flap phase" driver cloned from dragon would be subtly
wrong. This block should land as one descriptor-driven head
family, not a one-off.

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | 32 floor (`powered` bool × `rotation` 0–15; rotation 0 = south, +1 = 22.5° toward west) + 8 wall (`facing` × `powered`); one item serves both forms |
| Hardness/blast | 1.0 / 1.0 |
| Tool | none accelerates breaking (no assigned tool); 1.5 s by hand or any tool; always drops itself |
| Drops | itself, incl. always on explosion (no decay loss) |
| Emission | 0 |
| Light blocking | filterLight 0, transparent class |
| Map colour | **0 NONE** |
| Sound | stone sound type (Wiki Java table) |
| Flammable | no; does not catch fire from lava |
| Waterloggable | **no in Java** (Bedrock yes — clone trap, do not copy) |
| Placement | on top of a block: 16 rotations from placer yaw (sign-like); on a side face: wall form, 4 facings; sneak-click places on top of / beside another head; placing on a note block needs no sneak |
| Powered animation | while `powered`, ears flap: **right 2×/s, left 2.5×/s** (asymmetric — do not clone dragon's single 2 Hz phase); ear phase behaviour on unpower [verify]; same animation while worn by a horizontally moving player/zombie/skeleton/armour stand (not with `NoGravity`) |
| Worn | helmet slot, overlays skin second layer, no armour value; **piglin + piglin-brute detection range ×0.5**, stacking multiplicatively with sneak and Invisibility reductions; wearer hidden on locator bar |
| Note block | placed **above** a note block → plays piglin `ambient` snort (`block.note_block.imitate.piglin`, volume 1.98); block below the note block is irrelevant |
| Piston | push reaction Destroy: pushed → destroyed-as-item; sticky piston cannot pull it |
| Dispenser | can equip onto player/mob/armour stand with empty helmet slot in the faced cell |
| Firework star | ingredient (head + gunpowder + dye → creeper-shape star) |
| Enchantments | Curse of Binding / Vanishing only, anvil-only |
| Rarity | uncommon item tier |
| Source | **only** a piglin killed by a charged creeper's explosion (100%, Looting irrelevant); Java: if several eligible mobs die to one explosion, exactly **one** head drops from a randomly chosen victim (Bedrock drops all — clone trap); piglin brutes and zombified piglins do **not** drop it [verify brute/zombified exclusion against decompiled loot]; no recipe |
| Block entity | `skull` BE attached, but for piglin it carries nothing functional (custom_name only; profile/note_block_sound are player-head-only) — do not invent a payload |
| Model | custom entity-style model (head + snout + two independently pivoted ears), textured from the piglin entity texture, not a block tile; outline/collision extents [verify against Mojang model — do not guess] |

Negatives to pin: not waterloggable (Java), no recipe, no
ordinary piglin death drop (charged creeper only), emits no
redstone power, not a beacon base, not fuel, wearing it does
not pacify piglins (gold armour does that — separate system;
the head only shrinks detection range).

## 2. Current ZaCraftntion

- No `zc:piglin_head` anywhere in `crates/` (grep 2026-12-26);
  no head/skull of any species exists yet, and no piglin,
  piglin brute, creeper, or lightning either — both the block
  and its entire survival chain are absent.
- **No texture available**: Faithful sparse clones
  (`~/workspace/faithful-ref/f32|f64`) contain only
  `textures/block/`; the head model is textured from the
  piglin entity texture sheet, which is not in either clone
  and not in the bundled packs (tiles are block-face tiles in
  the `BUILTIN_TILE_COUNT` atlas). Sourcing the Faithful
  entity texture + licence check is a prerequisite, not a
  copy step.
- Meshing is single-box: `non_full_extents` in
  `crates/zc-meshing/src/mesher.rs` returns one `BoxExtents`
  per state (torch/lantern/lever/carpet/farmland/wire, else an
  8/16 fallback cube) with stretched-tile UVs. No multi-box
  model, no per-box UV regions, no rotation of geometry
  (16 yaw steps), no animated sub-part — and piglin needs
  *two* sub-parts on *different* periods (0.5 s vs 0.4 s),
  so the animation driver must be per-part, not per-block.
  Physics extents are a duplicated table that must move in
  lockstep.
- Placement: `try_place` in `crates/zc-sim/src/interaction.rs`
  orients command blocks/pistons from look and logs from
  `hit.face`, so yaw-quantised rotation (16 steps) and
  clicked-face wall/floor form selection are expressible
  patterns — but neither exists for heads, and there is no
  sneak-bypass for placing against another head (lever toggle
  is still hard-coded in `try_place`).
- Redstone: behaviour has wire/lever/torch/lamp/piston/
  command-block arms and schedule-only `neighbor_changed`;
  `is_lamp_powered` in `crates/zc-behavior/src/redstone.rs`
  is the reusable power query, but nothing maintains a
  `powered` bit on a passive block or drives a client-side
  animation phase. The ear animation is render-time state
  keyed off `powered` + time — no animated block model
  exists anywhere yet.
- Note block is one inert state (603) with no `instrument`
  field, no powered edge, no audio — the snort consumer has
  nowhere to hang (shared with every head + note-block wave).
- No armour/equipment slots, no helmet rendering, no mob
  detection-range model to halve (zombie chase is a flat
  constant), no dispenser, no firework stars, no
  anvil/enchantments, no locator bar.
- Piston `PushReaction::Destroy` schema exists and the piston
  classifies it Poppable (`crates/zc-behavior/src/piston.rs`),
  but the pop path currently drops nothing (melon/dragon-egg
  gap), so even the destroy-as-item rule would silently eat
  the head today. Explosion always-drop likewise has no
  per-block exemption channel yet.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent entirely (40 states/item) | H | head-family descriptor wave |
| 2 | Multi-box model + two asymmetric ear animations + 16-yaw geometry rotation | H | custom-model system (candle/lever/stairs class) + per-part animated sub-parts |
| 3 | Entity texture not in Faithful clones/packs | H | fetch Faithful entity sheet, licence/credit check |
| 4 | `powered` maintenance + ear phase (freeze/reset on unpower) | M | neighbour-update seam + render animation clock |
| 5 | Floor/wall form + rotation placement, sneak-place on heads | M | placement-context work in sim (patterns exist) |
| 6 | Worn helmet + piglin/brute detection ×0.5 (stacking) | M | armour/equipment + piglin AI + detection model |
| 7 | Survival source: piglin + charged creeper + one-head-per-explosion rule | M | Nether/piglin, creeper, lightning, explosion kill attribution |
| 8 | Note-block snort instrument | M | note-block wave (instrument field + audio licensing; Mojang samples must not be bundled) |
| 9 | Piston destroy / explosion always-drop drop nothing today | M | shared loot-roll channel + explosion exemption |
| 10 | Dispenser equip, firework-star recipe, anvil curses, uncommon rarity | L | dispenser / fireworks / enchanting / item-rarity field |

## 4. Plan (dependency-ordered)

1. **Family descriptor first**: one head table (7 species ×
   floor/wall, animated flag dragon/piglin with per-part
   periods, note instrument, detection-reduction species
   mapping — piglin head → piglin + brute) so 280 states land
   as data, not 14 code paths. Piglin rows: 40 states,
   1 item, hardness/blast 1.0, opacity 0, map 0, stone sound,
   push Destroy, self-drop, no tool gate, not waterloggable.
   Pin tests per value, incl. the Java negatives.
2. **Texture**: pull the Faithful piglin entity texture into
   both packs under the existing Faithful licence/credit
   rules; decide atlas home (entity sheet vs block atlas —
   UV regions, not a face tile).
3. **Model**: exact multi-box head/snout/ears with cropped
   UVs and independent ear pivots, geometry rotated by
   `rotation`/wall `facing`; extents `[verify]` from Mojang
   model, shared by meshing + physics + raycast. No
   stretched-tile interim — that is the approximation class
   already rejected.
4. **Placement**: top face → floor form, rotation =
   quantised placer yaw (16 steps, sign convention,
   rotation 0 = south); side face → wall form facing
   outward; sneak-bypass so heads can be placed against
   heads. Support-loss behaviour [verify: heads float vs
   pop] before pinning.
5. **Powered ears**: neighbour updates maintain `powered`
   (reuse `is_lamp_powered` query); renderer animates right
   ear at 2 Hz and left at 2.5 Hz while powered, phase on
   unpower [verify]; worn-by-moving-wearer uses the same
   per-part animation driver.
6. **Consumers as their systems land**: helmet slot +
   detection ×0.5 stacking with armour/piglin AI; snort with
   note-block wave (original/licensed audio only); dispenser
   equip; firework-star recipe; anvil curses; uncommon
   rarity; locator-bar hiding.
7. **Source**: piglin + creeper + lightning waves — charged
   explosion kill drops exactly one head per explosion from
   a random eligible victim; brute/zombified exclusion
   pinned by test.

## 5. Owner questions

- Land the whole 7-head family in one descriptor wave
  (280 states) or dragon+piglin first as the animated
  proving pair? Recommend family data together (schema is
  identical; per-head waves would re-litigate placement
  seven times), animation driver proven on these two.
- Hold the block until the multi-box model system exists, or
  land rows creative-only with no model (invisible/
  placeholder)? Recommend hold — a stretched-tile head is
  the exact fake parity flagged for candle/lever.
- `--` criteria: recommend after model + placement rotation +
  powered asymmetric ears + piston/explosion drop pass
  tests; worn disguise, note-block snort, and charged-
  creeper source as named deferrals, unless owner wants the
  full survival loop.
