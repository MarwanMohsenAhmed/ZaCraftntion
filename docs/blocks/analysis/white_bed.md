# white_bed (all 16 beds) — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, items, tiles, or behavior in
`crates/`; only BLOCK-LIST entries `white_bed` … `black_bed`). Java
Edition is the target unless stated. Sources: PrismarineJS
minecraft-data 26.1 + 1.21.11 `blocks.json`/`items.json`/`recipes.json`
(local `~/workspace/minecraft-data-ref/`, read directly), Minecraft
Wiki "Bed" (from knowledge, flagged `[verify]` where a number must be
re-read before coding), and the current ZaCraftntion code cited inline.
No state/tile/item ids are claimed — allocation is the parent's
serialised job; this file states counts only (**256 states** = 16
colours × 16, **16 items**, tile count is a real problem, §3.2).

## 0. Verdict in one paragraph

A bed is not a cube with a recipe; it is the programme's first
**two-cell block** plus a **player-state system** (sleep, respawn
point, wake position) that touches four owners at once: placement and
partner-removal in `zc-sim`, shape/meshing in `zc-meshing` +
`zc-physics`, time/weather/monster queries at the composition root
(today the viewer example, which owns `day_ticks`, health, the death
screen, and entities), and persistence in `zc-save` (v1 has no player
data at all). The static row is trivial (0.2/0.2, stack-1 item), but
three structural facts dominate: (1) `try_place` produces exactly one
`BlockEdit` and validates exactly one cell — a bed needs atomic
two-cell placement and partner cleanup on **every** removal path
(mine, creative break, explosion, piston, setblock), the same
edit-application seam the dispenser spill and sponge absorption
analyses already demand; (2) Faithful ships 7 bed tiles per colour =
112 tiles, and the atlas is at 181/256 — naive bundling overflows it,
so an atlas/UV decision is a prerequisite, not a detail; (3) sleep
semantics (night window, monster proximity, weather clear, phantom
insomnia reset, wake/respawn safe-spot search) have no home yet:
there is no weather, no phantom, no respawn-point storage, and day
length is a user setting in the viewer, not the fixed 24,000-tick
Minecraft day the sleep window is defined against. Recommended
landing order: descriptor + states + shape + two-cell place/break
(creative-verifiable), then use-on-block + sleep/respawn at the root,
then dimension-explosion when an environment descriptor exists.

## 1. Minecraft spec

### 1.1 Identity and static properties

16 blocks (`white_bed` … `black_bed`, dye-colour order as in
BLOCK-LIST), each 16 states: `facing` ∈ {north, south, west, east} ×
`occupied` ∈ {false, true} × `part` ∈ {head, foot} (dump: white_bed
block 110, states 1931–1946 in 26.1, default 1934; identical shape in
1.21.11; item stack **1** — beds do not stack). Total 256 states,
which is affordable in u16 but is the largest single family allocation
so far (leaves were 224 for 8 species).

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 0.2 / 0.2 | dump + Wiki |
| Tool | axe-effective; hand harvests and drops the bed | Wiki [verify tag] |
| Transparent / light | transparent, `filterLight` 0, emission 0 | dump |
| Shape / collision | full footprint, height **9/16** (0.5625) both parts; legs are visual only | Wiki |
| Map colour | per colour [verify exact ids; do not clone wool blindly] | Wiki |
| Sound | wood sound type | Wiki |
| Flammable | yes [verify odds] | Wiki |
| Piston | destroyed when pushed (push reaction Destroy) [verify] | Wiki |
| Waterlogging | no; not waterloggable | Wiki |
| Fuel / compost | neither | Wiki |
| Comparator | signal 15 while occupied [verify] | Wiki |
| Fall damage | landing on a bed halves fall damage; no bounce in JE | Wiki |
| Block entity | yes in JE (rendering + sleeping occupant); no inventory | Wiki |

Breaking either part drops **one** bed item (that colour) and removes
the other part with no second drop; creative breaking drops nothing
and still removes both. An occupied bed (villager sleeping) — breaking
it wakes/ejects the sleeper [verify exact behaviour].

### 1.2 Obtaining

- Crafting (dump-verified shaped 3×2): **3 wool of one colour** (top
  row) + **3 planks of any one species** (bottom row; dump lists a
  variant per plank species) → 1 bed of the wool colour. Mixed wool
  colours do not craft. Our recipe model expresses this as exact
  wool ×3 + `PLANKS` any-of ×3 — but note the any-of group sums
  across species, so mixed planks would craft here and not in
  Minecraft (same documented debt as the 4→3 wood recipes).
- Dyeing (dump-verified shapeless): any bed + 1 dye → bed of the dye
  colour. Needs 16 dye items (absent) — defer, record the shape.
- Generation: village houses (colour by biome/profession), igloo,
  ancient city [verify list]. Shepherd villagers sell beds. All
  structure/trading scope, absent here.
- Renewable via sheep wool + planks once sheep exist.

### 1.3 Placement

- The clicked-adjacent cell becomes the **foot**; the **head** extends
  one cell further in the player's horizontal facing direction (the
  direction the player looks, snapped to cardinal — the bed points
  away from the player). `facing` records foot→head direction.
- Both cells must be replaceable (air/fluid/plant class); if either is
  blocked, placement refuses entirely — never a half bed. Neither
  part requires support below: beds float, and removing support
  afterwards does nothing.
- The player-overlap check must cover both cells.
- If one part is later removed or replaced by any path, the other
  part removes itself in the neighbour update (no drop). A bed whose
  partner cell holds a mismatched state (wrong part/facing/colour)
  likewise self-removes — this is the invariant that makes
  setblock/clone/piston edge cases converge instead of corrupting.

### 1.4 Sleeping (use on either part)

Right-clicking a bed attempts sleep; outcomes in JE order [verify
exact ordering/wording before coding messages]:

1. **Dimension where beds don't work** (Nether/End, `bedWorks=false`):
   the bed **explodes** — power 5, sets fire, destroys the bed,
   damages entities. This is an explosion-engine call, not a message.
2. **Daytime and not thunderstorm**: "You can sleep only at night or
   during thunderstorms" — but the **respawn point is still set**
   ("Respawn point set"). Clicking a bed always updates respawn in a
   bed-works dimension, sleep or not.
3. **Occupied**: "This bed is occupied".
4. **Monsters nearby**: "You may not rest now; there are monsters
   nearby" — a hostile mob within roughly 8 blocks horizontally /
   5 vertically [verify exact box]. Respawn point still set [verify].
5. **Too far** from the bed: refused by interaction range as usual.

Sleepable window: day time **12542–23459** (of 24000), or any time
during a thunderstorm. On success: the player lies in the bed
(`occupied=true` on both parts [verify both or head only]), screen
fades over ~100 ticks (5 s), then time skips to dawn (day time 0 of
next day), weather clears (rain/thunder timers reset), and the
phantom insomnia statistic (`time_since_rest`) resets. No healing, no
hunger change. Leaving the bed early (button) wakes without skipping.
Wake position is a safe spot beside the bed (search around both
parts; on top if boxed in). In multiplayer a percentage of players
must sleep (`playersSleepingPercentage` gamerule) — single-player
here, but the sleep state machine should not hard-code "one player =
skip" in a way that blocks it later.

Villagers also claim and sleep in beds at night (occupied state,
golem-spawning village mechanics) — entity-AI scope, recorded, not
v1. Cats sleeping on beds / morning gifts likewise deferred.

### 1.5 Respawn point

- Set by clicking a bed (any outcome except explosion/occupied
  [verify occupied case]), stored per player with dimension +
  position + facing.
- On death, respawn beside the bed if it still exists (either part
  present and consistent) and a safe spot exists around it; otherwise
  "Your home bed was missing or obstructed" and world spawn is used.
  The stored point is **not** cleared by a failed respawn in JE
  [verify].
- Respawn anchor is the Nether counterpart (charge-based, explodes
  in overworld) — separate block, same storage slot design.

## 2. Current ZaCraftntion state (gaps)

1. **Absent entirely.** No bed states/items/tiles; `grep bed crates/`
   hits only bedrock. Wool (wave 21) and planks exist, so the recipe
   ingredients are ready; dyes do not.
2. **Single-cell placement.** `zc-sim/src/interaction.rs::try_place`
   orients one `place_id`, validates one cell (replaceable, sapling
   soil, player overlap), and returns one `BlockEdit`. There is no
   multi-cell placement, no facing-from-yaw helper for horizontal
   cardinal (command/piston use 6-way `facing_from_look`), and no
   use-on-block action distinct from place (lever toggling is the
   only precedent and lives viewer-side). Breaking is likewise
   single-cell in sim (creative) and viewer (survival mining), so
   partner removal has nowhere central to live yet — exactly the
   edit-application seam dispenser §2/sponge §2 already specify.
   Build it once, beds/dispenser/sponge/concrete-powder all consume.
3. **Shape system is one box.** `BlockShape::NonFull` +
   `non_full_extents` (meshing) duplicated in `zc-physics/shapes.rs`.
   A bed part is one box `[0,0,0]–[1,9/16,1]`, which fits — but the
   visual model (frame, blanket, pillow, legs) is multi-box with
   per-face tiles; v1 single-box rendering with correct top/side/end
   tiles is honest, legs/pillow relief deferred. The meshing/physics
   extents duplication must gain the bed row in both places (known
   drift class; a shared table would be better).
4. **Atlas capacity.** 181/256 tiles used. Faithful bed tiles per
   colour: `foot_up, head_up, foot_east, foot_south, foot_west,
   head_east, head_west` (7) + shared `bed_head_north`, `bed_down`
   = 7×16+2 = **114 new tiles → 295 > 256**. Options: (a) grow the
   atlas grid 16×16 → 32×16 (512; untinted mask words and the WGSL
   uniform grow with it; Vega VRAM doubles at 64x — owner call);
   (b) UV rotation/flip in the mesher so one side tile serves
   east/west/south (4 tiles/colour + 2 shared = 66 → 247, fits, but
   blanket pattern direction must be checked per face); (c) tint a
   white-bed tile set per colour via per-vertex RGB (needs the
   per-biome tint work; blanket pattern is coloured, not greyscale,
   so tinting distorts it — reject). Recommend (b) now, (a) when the
   next family forces it anyway (doors/signs/shelves are coming).
5. **Time is viewer-owned and configurable.** `day_ticks` advances
   modulo `ui_settings.day_length_ticks` (user setting), starting at
   1000. Minecraft's sleep window is defined on a fixed 24000 day.
   Either sleep logic maps the window proportionally onto the
   configured day length (deviation, documented) or time ownership
   moves into sim with 24000 canonical and the setting becomes a
   rate multiplier. Owner decision; do not silently pick.
6. **No weather, no phantom, no insomnia stat.** Thunderstorm sleep,
   weather clearing, and phantom reset have no consumers; record as
   deferrals with the constants above so the weather wave wires them.
7. **No respawn-point storage or persistence.** Death opens
   `Screen::Death` in the viewer; respawn returns to world spawn,
   health reset to 20. `zc-save` v1 (`ZCSAVE01`) stores world
   sections only — no player position/health/respawn. Bed respawn
   needs a player section in save v2 (position, health, respawn
   point+dimension, time of day — all currently lost on load).
8. **Monster-proximity query** has the data (viewer owns
   `EntityStore`, zombies exist) but no "hostile within box" helper
   and no message/UI toast channel for refusal reasons — sleep
   refusals need a player-visible message path (chat line precedent
   exists via commands).
9. **Item stack size**: `block_item` hard-codes `max_stack: 64`;
   beds need a stack-1 block-item constructor. Inventory merge logic
   already respects `max_stack`.
10. **Explosion**: TNT engine is radius-4, no fire, no entity damage
    parity yet. Bed explosion is power 5 + fire — gated on the
    environment descriptor (`bed_works`/ultrawarm, shared with wet
    sponge drying and lava tick delay) plus fire engine. Until
    dimensions exist it is unreachable code; do not fake it in the
    overworld.
11. **Fall-damage halving** needs a landing-surface query in physics/
    viewer damage path (currently mob fall damage only; player fall
    damage state should be checked when wiring).

## 3. Architecture plan (dependency order)

### 3.1 Descriptor + states (zc-registry)

`BED_COLOURS` table (name, wool item key, dye key, map colour) ×
state encoder `bed_state(colour, facing, part, occupied)` /
`bed_props(id)`, mirroring `LEAVES_SPECIES`. Keys
`zc:<colour>_bed/<facing>.<part>[.occupied]` so save palettes stay
readable. Props: hardness/blast 0.2, axe, push Destroy, flammable
[verify odds], spawn_surface false (9/16 top is not a spawn floor
[verify]), sight/opacity 0, drop = own item (loot arm must drop
once — see §3.3). Items: stack-1 constructor, 16 rows appended.
Recipes: exact wool ×3 + PLANKS any-of ×3 per colour (mixed-plank
debt documented); dye recipes when dyes land.

### 3.2 Tiles + meshing (zc-meshing, zc-render)

Decide atlas strategy first (§2.4, owner Q1). Mesher: NonFull box
9/16, tile selection by (colour, part, facing, face): top =
foot_up/head_up rotated so pillow is at head end, head end face =
shared `bed_head_north`, foot end + sides per orientation, bottom =
`bed_down`. UV rotation support in the mesher is the enabling work
for option (b) and is independently needed for lying logs. Physics
extents row added in the same commit. Creative inventory: one entry
per colour (foot, unoccupied, facing north as the item state);
hide the other 240 states semantically via `bed_props`, not an id
list.

### 3.3 Two-cell placement + partner invariant (zc-sim, zc-behavior)

- `try_place` bed branch: facing from player yaw (cardinal), foot =
  target cell, head = foot + facing; validate both replaceable,
  both in bounds/loaded, neither overlaps player; apply both edits
  atomically. `ActionOutcome` must carry a small edit list (or a
  second optional edit) — check viewer/replay consumers of
  `BlockEdit` before choosing; replay determinism must record both.
- Partner cleanup at the shared edit-application layer: any edit
  that removes/replaces a bed part emits removal of the partner
  (no drop), and mining loot resolves once from whichever part was
  mined. Explosion and piston paths go through the same layer or
  beds leak half-states. Scheduled-step fallback (delay 1, like
  plants) is observable-wrong (half bed visible/tickable for a
  tick); prefer the immediate neighbour-update seam.
- Occupied beds: breaking while occupied — decide with villager
  scope; v1 player-only sleeping means occupied only during sleep,
  and the sleeper cannot mine, so the case is explosion/piston only.

### 3.4 Use-on-block + sleep/respawn (zc-sim seam, root state machine)

- Sim gains a use action (right-click on block, before place
  attempt, sneak bypasses use and places — Minecraft rule, currently
  absent generally). Bed use returns an intent (like command
  `triggers`); the root owns time/entities/health/messages and runs
  the §1.4 outcome ladder.
- Sleep state: `Sleeping { bed_pos, ticks }` at root; fade via UI,
  wake button, time skip + weather/insomnia hooks as no-ops until
  those systems exist (named, not silent). Occupied state written
  on sleep start, cleared on wake/death/bed removal.
- Respawn point stored at root + save v2 player section; death
  screen respawn validates bed and searches safe spots around both
  parts (standable = solid below, 2 air, not in fluid [verify JE
  search order]); failure message + world spawn.
- Monster check: hostile-kind query over `EntityStore` in the
  [verify] box around the bed head/foot.

### 3.5 Deferred, recorded not faked

Dimension explosion (environment descriptor + fire), villager/cat
bed use, dye recipes (dyes absent), comparator occupied signal
(comparator absent), phantom/weather hooks, pillow/leg model
relief, bounce (not JE), bed-as-fuel (not JE).

## 4. Test pins (exact)

- State round-trip: all 256 `bed_state`/`bed_props`; colour order
  matches wool/dye order; item state = foot/unoccupied.
- Placement: 4 yaws → correct facing/foot/head cells; head cell
  blocked → refuse, foot cell unchanged; replaceable head (grass
  plant) → placed; overlap either cell → refuse; floating placement
  allowed; support removal afterwards → bed stays.
- Partner invariant: mine foot → head gone, exactly one bed item;
  mine head → same; creative break → both gone, no drop; explosion
  covering one part → both gone, drop count per explosion rules;
  piston into bed → bed destroyed, one drop [verify]; setblock
  replacing one part → partner self-removes next update, no drop.
- Shape: collision/raycast height 9/16 both parts; stand on bed,
  step-assist 0.6 climbs it [verify JE step behaviour]; fall onto
  bed = half damage.
- Sleep ladder: daytime click → respawn set + message, no sleep;
  night click → occupied, fade, wake at dawn, time exactly dawn;
  monster in box → refused + message; occupied → refused; wake
  early → occupied cleared, time unchanged; bed broken during
  sleep (explosion) → wake, no crash, respawn validation on death.
- Respawn: die with intact bed → spawn beside it; bed removed →
  message + world spawn; bed boxed in → on-top or failure per JE
  search [verify]; respawn persists across save/load (save v2).
- Recipes: 3 white wool + 3 oak planks → white bed; mixed wool →
  refuse; stack limit 1 (two beds never merge in inventory).
- Atlas: every colour/part/facing/face resolves a non-missing tile;
  pillow texture at head end for all 4 facings (screenshot pin).

## 5. Owner questions

1. Atlas: UV-rotation (fits 247/256, mesher work) vs grow to
   32×16 now (VRAM on Vega at 64x) vs both?
2. Day length: sleep window proportional to the day-length setting,
   or canonical 24000 in sim with setting as rate?
3. `--` criteria: place/break/shape/recipe only, or held until
   sleep+respawn land (recommended: sleep+respawn is the block's
   identity, hold)?
4. Save v2 player section now (respawn/position/health/time) or
   respawn session-only first?
5. Villager sleeping in scope for the bed wave or entity-AI wave
   (recommend latter; occupied state still landed for player)?
