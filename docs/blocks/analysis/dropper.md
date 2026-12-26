# dropper — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behavior in
`crates/`; only the BLOCK-LIST entry). Java Edition is the target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 (local
`~/workspace/minecraft-data-ref/`, read directly), Minecraft Wiki
"Dropper", and `docs/blocks/analysis/dispenser.md` (the sibling
machine, already analysed). No state/tile/item ids are claimed —
allocation is the parent's serialised job; counts only (12 states,
1 item, 2 new tiles).

## 0. Verdict in one paragraph

The dropper is the dispenser's sibling machine with exactly two
behavioural differences and one recipe difference, and it must be
built as the same kind-parameterised container block entity, not as a
second implementation: (1) it has **no special item behaviours** —
arrows, buckets, bone meal, shears, spawn eggs all just eject as
items; (2) when its output faces a **container**, it **inserts** one
item into that container instead of ejecting into the world — this is
the identity feature (item elevators, sorter feeds) and the reason a
naive "dispenser without specials" clone is wrong; (3) recipe is
7 cobblestone + redstone dust, no bow, so unlike the dispenser it is
survival-craftable the moment the machine lands (both ingredients
already exist in `zc-items`). Everything else — 9 slots, `triggered`
rising-edge state machine, 4-tick delay, quasi-connectivity, spill on
removal, comparator fullness, piston immovability — is shared with
the dispenser and specified there; this file pins only the deltas and
the shared-architecture consequences.

## 1. Minecraft spec

### 1.1 Identity and static properties

One block, 12 states: `facing` ∈ {north, east, south, west, up, down}
× `triggered` ∈ {false, true} (dump: 26.1 block 483, states
11432–11443, default 11433; 1.21.11 block 481, states 11230–11241;
item stack 64).

| Property | Value |
|---|---|
| Hardness / blast resistance | 3.5 / 3.5 (dump) |
| Tool | `mineable/pickaxe`, **any** pickaxe tier harvests; hand breaks slowly, contents spill, block lost |
| Light | opaque, `filterLight` 15, emission 0 |
| Shape | full cube |
| Map colour | 11 STONE `[verify]` |
| Sound | stone; click on activation (higher pitch when empty), smoke particle |
| Note-block instrument | bass drum `[verify]` |
| Flammable | no |
| Piston | immovable in Java (block entity); push reaction Block |
| Redstone | opaque conductor; comparator reads container fullness |

Mining ticks follow the dispenser row exactly (hand 350 no drop,
wooden pickaxe 53, stone 27) via the existing mining formula; the
registry row is `ToolTag::Pickaxe`, lowest tier,
`requires_correct_tool = true`.

### 1.2 Obtaining

- Crafting (shaped 3×3): cobblestone ×7 frame, redstone dust centre
  → 1 dropper. Both ingredients exist today (`zc:cobblestone`,
  `zc:redstone`), so no pulled-forward item is needed — the only
  blocker is the machine itself.
- Mining with a pickaxe drops the dropper and spills all contents;
  contents never stay inside the dropped item. Explosion destruction
  spills contents `[verify loot decay on contents]`.
- No structure generation of note (trial chambers use dispensers).

### 1.3 Placement and container

- Output faces **toward the placing player**, any of 6 directions
  (dominant look axis inverted), `triggered=false`, empty BE.
  Same placement arm as dispenser; do not clone command-block facing.
- 9 slots, GUI "Dropper", sneak-place bypass, shift-click transfers,
  rename/lock deferred with the container family.

### 1.4 Activation (shared with dispenser)

Rising edge only: neighbor update while powered (directly or by
**quasi-connectivity** — cell above would be powered) and
`triggered=false` sets `triggered=true` and schedules the action
**4 game ticks** later; falling edge clears `triggered`; the
scheduled action fires regardless of power at fire time; holding
power never re-fires. Full state machine, activation source set, and
the immediate neighbor-update seam requirement are specified in
`dispenser.md` §1.4/§3 and apply unchanged.

### 1.5 The action: insert or eject

On the scheduled tick, one item is chosen from a **random non-empty
slot** (uniform among occupied slots, not weighted by stack size
`[verify]`):

1. **Facing a container** (chest, barrel, hopper, furnace, another
   dropper/dispenser, shulker box, etc. — anything with an inventory
   the dropper can insert into, respecting sided rules: e.g. furnace
   top = input, side = fuel, bottom refuses `[verify sided table]`):
   insert **one** item from the chosen slot into the target,
   merging with existing stacks first, then empty slots. If the
   target cannot accept that item, the dropper does **not** fall back
   to ejecting and does not try another slot — nothing moves, but
   the click still plays `[verify]`. This no-fallback rule is what
   makes dropper chains deterministic sorters; getting it wrong
   (ejecting when full) breaks every item elevator.
2. **Facing anything else** (air, solid, fluid, non-container):
   eject one item as an item entity from the output face with a
   weaker, more downward-biased velocity than the dispenser's
   default eject (dropper eject speed ≈ 0.2 blocks/tick horizontal
   with random spread, vs dispenser ≈ 0.3 `[verify exact constants
   against decompiled]`). Facing up, the item pops up and falls back
   onto the dropper — the classic elevator relies on insertion, not
   ejection, for upward transport.
3. **Empty**: click at higher pitch, nothing else.
4. No item is ever "used": arrows don't shoot, buckets don't pour,
   bone meal doesn't fertilise, TNT doesn't prime. Pin as explicit
   negatives so the dispenser special-behaviour table can never leak
   into the dropper kind.

Comparator fullness uses the standard container formula (shared,
`dispenser.md` §1.5): signal from occupied-slot fraction and stack
fullness, 0 when empty, 15 when completely full.

## 2. Current ZaCraftntion behaviour

Nothing exists: no states, no item, no tiles (`dropper_front` /
`dropper_front_vertical` Faithful tiles not yet copied), no BE store,
no container GUI, no immediate neighbor-update seam, no insertion
target concept. The dispenser analysis already designs all shared
pieces: plain-data BE store in `zc-world` (item keys, not `ItemId`,
due to dependency walls), kind-parameterised machine, root-side
executor intent channel (behavior cannot see `zc-items`), spill
centralised at edit application, save section, replay hash.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | No BE store / container GUI / save section (shared dispenser/chest/furnace) | blocker |
| 2 | No immediate neighbor-update seam: `triggered` + 4-tick schedule must happen in the update, not a scheduled step (delay would become 5 / double-fire) | blocker |
| 3 | No insertion semantics: facing-container detection, sided rules, merge order, no-fallback-when-full | identity |
| 4 | No quasi-connectivity in power query | high |
| 5 | No comparator / analog signal channel for fullness | medium |
| 6 | Eject velocity constants unverified; item-entity spawn from face centre | medium |
| 7 | Spill on every removal path (mine/explosion/setblock/fill) not centralised | high |
| 8 | Click sound / smoke particle (no audio/particle systems) | low, deferred |
| 9 | Rename/lock NBT, structure loot | low, deferred |

## 4. Plan (dependency-ordered)

1. **Shared machine first** (with dispenser, one wave): BE store
   kind-parameterised `{Dispenser, Dropper, …}`, 12 states each,
   placement facing arm, `triggered` state machine on the immediate
   seam, quasi-connectivity, spill, GUI, save, comparator hook.
   Dropper adds no new architecture — only the action branch.
2. **Action executor** at composition root: random occupied slot;
   if facing cell holds a container BE, attempt insert-one with
   sided rules and no eject fallback; else eject with dropper
   velocity constants (verify against decompiled before coding).
3. **Item + recipe + tiles**: stack-64 item, 7 cobblestone +
   redstone recipe (resolvable today), `dropper_front` +
   `dropper_front_vertical` tiles, side/top shared with dispenser
   `[verify Faithful names in f32/f64 clones]`.
4. **Test matrix**: rising-edge only, depower-during-window still
   fires, quasi-connectivity fires, insert merges, full target =
   no move + no eject, upward chain elevator, empty click, spill on
   break/explosion, comparator 0/partial/15, piston cannot move,
   arrow/bucket/bone-meal eject as plain items (negatives).

## 5. Deferred, with reasons

Hopper transfer into/out of dropper (hopper wave; insertion target
table must include it then), sided-insertion completeness for every
future container (table grows per container wave), audio/particles,
rename/lock, minecart-with-hopper interactions.

## 6. Owner questions

1. Land dropper in the same wave as dispenser (recommended — one
   machine, two kinds, insertion proven immediately) vs dispenser
   alone first?
2. `--` criteria: recommended held until insert/eject/triggered/
   quasi/spill/comparator matrix passes; GUI polish not required.
3. Eject velocity + random-slot weighting: pull decompiled constants
   now or land Wiki approximations labelled `[verify]`?
