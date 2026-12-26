# respawn_anchor — deep analysis and exact-parity plan

Status: studied; absent entirely (only an unmarked BLOCK-LIST line).
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Respawn
Anchor" (accessed 2026-12-26), and the current ZaCraftntion code
cited inline. Uncertain values are flagged `[verify]`, never guessed.

## 0. Verdict in one paragraph

The respawn anchor is the Nether's bed: a 5-state (`charges` 0–4)
obsidian-class cube charged with glowstone blocks, which sets the
player's respawn point in the Nether only, consumes one charge per
respawn, and explodes at power 5 (bed-class, sets fire) if a charged
anchor is used in the Overworld or the End. Nothing of it exists
here — no states, item, tiles, recipe, or behaviour — and none of
its three identity systems exist either: there is no Nether (or any
dimension concept), no player respawn-point state (death is a viewer
health reset; `PlayerSave` has no respawn field), and no
use-on-block seam (`try_place` still hard-codes the lever toggle).
The static row is trivial and both recipe ingredients already exist
(crying obsidian state 830, glowstone + dust→block recipe), so the
recipe is landable the day the block is; but an inert anchor cube
would fake parity in exactly the dispenser/chest sense.
Recommendation: **hold the row** until at least charging + the
wrong-dimension explosion can land, and treat full parity as gated
on dimensions + the save player section shared with beds.
Allocation: **5 states, 1 item, 8 tiles** (side0–4, bottom,
top, top_off; top is an animated strip, cropped to first frame per
house rule), 0 block entity (charges are a block-state property).

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:respawn_anchor`, block + item, stack 64 | data (block 918, item 1398 in 26.1; 916/1397 in 1.21.11) |
| Block states | 5: `charges` 0–4, default 0 | data (states 21821–21825 in 26.1; 21619–21623 in 1.21.11) |
| Hardness | 50 | data + Wiki |
| Blast resistance | 1,200 | data (`resistance`) + Wiki |
| Luminous | by charge: **0 / 3 / 7 / 11 / 15** (`floor(15·charges/4)`) | Wiki; data `emitLight: 0` is only the default state |
| Light filtering | `filterLight = 15`, fully opaque | data |
| Collision / shape | full cube (`boundingBox: block`) | data |
| Tool | pickaxe, **diamond tier or better** | Wiki + data `harvestTools` = {diamond, netherite} only |
| Drops | itself, charges reset to 0, only with diamond/netherite pickaxe; otherwise nothing | Wiki + data (`drops: [respawn_anchor]`) |
| Flammable | no [verify] | obsidian family |
| Map color | [verify] (obsidian family suggests 29 COLOR_BLACK; do not assume) | — |
| Note-block instrument | [verify] (bass drum if obsidian family) | — |
| Sound type | dedicated `respawn_anchor` type [verify] | Wiki |
| Push reaction | **BLOCK: pistons cannot push or pull it** | Wiki |
| Tags | `dragon_immune` [verify], `mineable/pickaxe`, `needs_diamond_tool` | Wiki [verify] |
| Renewable | yes, via renewable crying obsidian (bartering) + glowstone | Wiki |

Breaking times identical to obsidian/crying obsidian: diamond
pickaxe 188 ticks (9.4 s) harvestable; hand 5000 ticks no drop.

### 1.2 Crafting (the only obtaining route)

6 crying obsidian (top and bottom rows) + 3 glowstone blocks
(middle row) → 1 respawn anchor, crafting table (full 3×3, not
inventory-legal). Never generates naturally, never in loot.
Crafted/placed anchor always starts at `charges = 0`; charge is
never stored in the item (breaking a charged anchor drops the plain
item, charges lost — no glowstone refund).

### 1.3 Charging

- Using a **glowstone block** (not dust) on the anchor adds 1
  charge, consuming the block (not in Creative [verify]), up to 4.
  The side dial texture (`side0`–`side4`) and emission step with
  each charge; the top texture switches `top_off` → animated `top`
  once charged.
- At 4 charges, further glowstone use does nothing to the anchor —
  the interaction falls through to the set-spawn/explode behaviour
  below (a full anchor in the Overworld explodes even with glowstone
  in hand; this ordering is the classic clone trap).
- A **dispenser** facing the anchor can charge it with glowstone
  (since 20w13a), same 4 cap.
- Sneak-use bypasses charging and places against it, as with all
  use-on-block interactions [verify exact precedence vs set-spawn].

### 1.4 Setting respawn and respawning (identity)

- Using a **charged** anchor (any hand except the charging case
  above) in the Nether sets the player's respawn point to the
  anchor, with the "Respawn point set" message. Setting does not
  consume a charge.
- On death, the player respawns at the anchor **even if they died
  in another dimension**, and **1 charge is consumed per respawn**
  (full anchor = 4 respawns). Respawn position is beside/above the
  anchor with vanilla safe-position search [verify exact algorithm];
  if no safe spot or the anchor is gone/empty at respawn time, the
  respawn point is invalid ("bed missing or obstructed" class
  message) and the player falls back to world spawn.
- The anchor shares the single respawn-point slot with beds:
  setting one replaces the other; it is not a backup.
- Using an **uncharged** anchor does nothing (no message, no
  explosion) in any dimension.

### 1.5 Wrong-dimension explosion (identity)

Using a charged anchor in the Overworld, the End, or any dimension
where anchors are disabled destroys the anchor (no drop) and
explodes with **power 5** (TNT is 4; bed-in-Nether is also 5),
setting fire to surrounding blocks. The anchor's own cell is treated
as blast resistance 100 (water-class) for the explosion calculation
[verify]. This makes it a deliberate instant explosive weapon in
the Overworld — behaviour, not a bug to soften.

### 1.6 Redstone

- Comparator reads charge: **0 / 3 / 7 / 11 / 15** for charges
  0–4 (same `floor(15·charges/4)` curve as emission).
- It emits no direct redstone power; it is not a power source.
  Conductor status: opaque cube, conducts like obsidian [verify].
- Dispenser charging (§1.3) is the only redstone-driven input.

### 1.7 Explicit negatives

Glowstone dust cannot charge it. It does not set respawn in the
Overworld/End (it explodes). Charges do not survive breaking,
piston moves (immovable anyway), or item form. It cannot be
charged past 4, and respawning never charges it. No natural
generation or loot source exists — do not fake one.

## 2. Current ZaCraftntion behaviour

- Absent entirely: `grep respawn_anchor crates/` is empty; the name
  exists only as an unmarked line in `docs/blocks/BLOCK-LIST.md`.
  No states, item row, tiles, recipe, or tests.
- Ingredients ready: crying obsidian state 830 (`emissive_cube`,
  diamond gate; its own analysis flags the missing
  `PushReaction::Block` — the anchor needs the same line), glowstone
  block item + 4 dust → 1 block recipe in `zc-items`. The anchor
  recipe (6 + 3, table-only) is expressible in the current
  `Recipe` schema the day the item exists.
- Faithful tiles verified in both f32/f64 clones:
  `respawn_anchor_side0..4`, `_bottom`, `_top_off` (32×32) and
  `_top` (32×1024 animated strip, `.mcmeta` present — crop to first
  frame per house rule, same as prismarine/magma). 8 tiles; side
  tile varies by charge state, top by charged/uncharged, bottom
  fixed — the mesher's per-state tile selection must express that
  (tile_for_face is state-aware for logs/leaves, so this is a table,
  not new infrastructure).
- **No dimensions**: the world is a single Overworld-like space; no
  dimension id on world, player, or save. "Nether only" and the
  wrong-dimension explosion have nothing to key on — in today's
  world every anchor use would be the explosion case.
- **No respawn-point state**: death is viewer-side
  (`zc-render/examples/viewer.rs`: health ≤ 0 opens the Death
  screen, health resets to 20); `PlayerSave`
  (`crates/zc-save/src/types.rs`) stores feet/velocity/yaw/pitch/
  fly/slot/hotbar/health — no respawn position, dimension, or
  forced flag. Beds wait on the same section.
- **No use-on-block seam**: `try_place`
  (`crates/zc-sim/src/interaction.rs`) hard-codes the lever toggle
  before hotbar validation; there is no held-item-aware use action,
  no sneak-bypass, and no way for behaviour to consume a held
  glowstone or trigger an explosion from interaction. The TNT
  explosion code (`zc-behavior/src/tnt.rs`) is radius-4-sphere,
  no fire, no entity damage — power 5 + fire-setting is new work
  on top of it, shared with beds.
- No comparator/analog channel (comparator absent), no dispenser,
  no message/chat feedback channel for "Respawn point set", zero
  tests (block absent).

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | No dimensions — Nether-only rule and wrong-dimension explosion unrepresentable; today's world is all explosion-case | H (identity) | XL: dimension system (world/player/save ids, Nether terrain) |
| 2 | No player respawn-point state or persistence (shared with beds); death is a viewer health reset | H (identity) | M: save player section + respawn resolution in sim, joint with beds |
| 3 | No use-on-block seam: charging (consume glowstone), set-spawn, sneak-bypass, full-anchor fall-through ordering | H (identity) | M: shared seam (axe strip/hoe/door/sign/candle wait on it) |
| 4 | Block itself absent: 5 charge states, item, 8 tiles, recipe, diamond gate, `PushReaction::Block`, per-charge emission 0/3/7/11/15 | H | S once 1–3 are decided; recipe ingredients already exist |
| 5 | Explosion parity: power 5, fire-setting, own-cell resistance 100, no drop — current TNT code is radius-4, no fire/entity damage | M | M: shared with bed explosion + explosion-parity work |
| 6 | Comparator charge readout 0/3/7/11/15 | M | S once comparator/analog channel exists |
| 7 | Dispenser charging | L | S once dispenser exists |
| 8 | Survival source chain: crying obsidian unobtainable (no ruined portals/bastions/bartering), glowstone creative-only (no Nether) | M | L: structures + piglin bartering + Nether (crying obsidian analysis) |
| 9 | Map color / instrument / sound group / dragon-immune tag unverified; no `instrument` field (shared) | L | XS pins once verified |
| 10 | Zero pin tests | L | XS with the row |

## 4. Plan (dependency order)

1. **Owner decision first**: hold the row until dimensions, or land
   a labelled creative-only row (5 states + recipe + charging +
   explosion in the single world, respawn-setting stubbed)? 
   Recommendation: hold behaviour, same rule as dispenser/chest/
   vault inert rows; a chargeable cube that only explodes teaches
   the wrong block. If landed early, the deviation must be recorded
   in the wave report, not silently shipped.
2. **Use-on-block seam** (`zc-sim`): held-item-aware use action with
   sneak-bypass, replacing the hard-coded lever toggle; anchor
   charging is a clean proving case (consume-or-refuse, cap,
   full-anchor fall-through to set-spawn/explode).
3. **Rows** (`zc-registry`/`zc-meshing`/`zc-items`): 5 states via
   per-charge `emissive_cube` variants (emission 0/3/7/11/15),
   hardness 50, blast 1200, diamond gate, `PushReaction::Block`
   (fix crying obsidian's missing line in the same pass), side/top
   tiles per charge (top strip cropped), item stack 64, recipe
   6 crying obsidian + 3 glowstone table-only, drop = plain item
   (charges reset) with diamond gate. Pin tests: emission curve,
   gate, push refusal, recipe, drop-reset.
4. **Respawn-point core** (joint with beds): respawn slot
   (dimension + pos + kind) in sim player state and save player
   section; death → resolve anchor (still present? charges > 0?
   safe spot?) → consume 1 charge → spawn, else invalid-point
   fallback to world spawn. Acceptance: 4 respawns from full,
   5th falls back; breaking the anchor invalidates; bed/anchor
   replace each other.
5. **Dimensions + Nether**: dimension ids through world/player/
   save; anchor usable only where `respawn_anchor_works`; charged
   use elsewhere → power-5 fire-setting explosion (step 6), anchor
   destroyed, no drop. Uncharged use is a no-op everywhere —
   pin both.
6. **Explosion parity slice**: power parameter, fire-setting,
   own-cell resistance, entity damage — shared with bed explosion;
   do not special-case the anchor.
7. **Consumers**: comparator readout on the analog channel,
   dispenser charging with the dispenser wave, "Respawn point set"
   feedback message, advancement hooks if/when they exist.
8. **Sources with their systems**: ruined portals / bastions /
   piglin bartering for crying obsidian, Nether glowstone — until
   then the anchor is creative-only even once craftable on paper.

## 5. Owner questions

- Land the row early as a labelled creative-only deviation
  (charging + explosion, no respawn), or hold for dimensions?
  (Recommended: hold behaviour; rows only with the seam.)
- `--` criteria: recommended only after charge → set → die →
  respawn ×4 → fallback works end-to-end in the Nether, plus
  wrong-dimension explosion and comparator readout; not for the
  static row + recipe alone.
- Does the respawn-point core land with beds first (Overworld,
  no dimensions needed) and the anchor follow, or together?
  (Recommended: beds first — it proves the save section sooner.)
- Explosion fire-setting: land with the anchor/bed slice, or wait
  for the full fire engine? (Recommended: wait; power-5 without
  fire is a labelled deviation, fake fire is worse.)
