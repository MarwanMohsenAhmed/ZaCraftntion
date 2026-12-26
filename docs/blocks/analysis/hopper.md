# hopper — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behavior in
`crates/`; only the BLOCK-LIST entry, and `grep hopper crates/` is
empty). Java Edition is the target. Sources: PrismarineJS
minecraft-data 26.1 + 1.21.11 (local `~/workspace/minecraft-data-ref/`,
read directly), Minecraft Wiki "Hopper", and the sibling container
analyses `dispenser.md` / `dropper.md` / `chest.md` / `furnace.md`.
No state/tile/item ids are claimed — allocation is the parent's
serialised job; counts only (10 states, 1 item, 3 new tiles).

## 0. Verdict in one paragraph

The hopper is the first **continuously ticking** container: a 5-slot
inventory with a block-entity ticker that every 8 game ticks pushes
one item into the container its nozzle faces, then pulls one item
from the container above it (or collects item entities from the cell
above), and locks all three functions while redstone-powered
(`enabled=false`). It is not a cube, not edge-triggered like the
dropper/dispenser, and not inert-registerable without faking parity:
a placed hopper that never moves items is the exact failure class
Marwan already called out on redstone/TNT. It should land as one
more kind in the shared container-BE machine (chest/dispenser/
dropper/furnace), plus the one genuinely new architecture piece it
forces: a **per-tick active-BE set** (the same piece furnace smelting
and campfire cooking need), because cooldown counting cannot ride
random tick (minutes of lag) or the scheduled queue alone (a failed
transfer retries next tick, and item-entity collection is checked
every tick). Registration-first still applies: states/item/tiles/
recipe can be allocated before the ticker, but `--` waits for
push/pull/collect/lock end-to-end.

## 1. Minecraft spec

### 1.1 Identity and static properties

One block, 10 states: `enabled` ∈ {true, false} × `facing` ∈
{down, north, south, west, east} — **never up** (dump: 26.1 block
477, states 11313–11322, default 11313 = enabled/down; 1.21.11
block 475, states 11111–11120; item stack 64). Identical in both
dumps.

| Property | Value |
|---|---|
| Hardness / blast resistance | 3.0 / 4.8 (dump) — **not** the dropper's 3.5/3.5; clone trap |
| Tool | `mineable/pickaxe`, **any** pickaxe tier harvests; hand breaks slowly, contents spill, block lost |
| Light | `transparent: true`, `filterLight` 0, emission 0 — light passes through; do not clone the opaque dropper row |
| Shape | funnel, not a cube: full-width top rim, tapered middle, small nozzle pointing along `facing` (exact voxel boxes `[verify Mojang model]`); collision = outline |
| Map colour | `[verify]` (iron-grey family; do not guess from the dropper's STONE) |
| Sound | metal `[verify]` |
| Note-block instrument | `[verify]` |
| Flammable | no |
| Piston | immovable in Java (block entity); push reaction Block |
| Redstone | non-conductor (transparent); comparator reads container fullness; powered ⇒ locked |
| Support | none — floats anywhere, no support pop |

Mining: registry row `ToolTag::Pickaxe`, lowest tier,
`requires_correct_tool = true`; ticks via the existing mining
formula (hand slow + no drop, any pickaxe harvests + spill).

### 1.2 Obtaining

- Crafting (shaped): 5 iron ingots (V shape) + 1 chest centre →
  1 hopper. Iron ingot exists (`zc:iron_ingot`); **chest does not**
  (no chest block/item in tree — barrel 872 is inert), so the
  recipe is blocked on the chest wave, unlike the dropper whose
  ingredients already resolve. Creative-only until then.
- Mining with a pickaxe drops the hopper and spills all 5 slots;
  contents never stay inside the dropped item. Explosion likewise
  spills `[verify loot decay on contents]`.
- Generation: above barrels in trial chambers (structure wave,
  deferred). Minecart with hopper is a separate entity/item
  (5 slots, no 8-tick cooldown — pulls every tick); not this block.

### 1.3 Placement and container

- Nozzle `facing` points **toward the block face clicked**: click a
  side face ⇒ nozzle into that block; click a top face ⇒ down;
  click a bottom face ⇒ down (never up). This is clicked-face
  placement, not the dropper's look-direction facing and not the
  log-axis rule — a third placement arm, needs the clicked face +
  hit context the sim does not yet pass to `try_place`.
- `enabled=true` at placement unless already powered, in which case
  the first neighbor update locks it `[verify same-tick]`.
- 5 slots, GUI "Hopper", sneak-place bypass (placing against a
  container without sneak opens that container instead — the
  use-on-block seam), shift-click transfers, rename/lock deferred
  with the container family.

### 1.4 The ticker: push, then pull/collect, 8-tick cooldown

The identity. A block-entity ticker runs every game tick:

1. **Cooldown**: after any successful transfer (push, pull, or
   collect) the hopper waits **8 game ticks** (0.4 s; 2.5 items/s;
   9,000/hour) before acting again. Failed attempts do **not** set
   the cooldown — an idle hopper with nothing to move retries every
   tick (this is the classic hopper-lag source; exact retry
   behaviour when full/blocked `[verify decompiled]`).
2. **Push first**: one item from the first non-empty slot (slot
   order, not random — opposite of the dropper) into the container
   in the `facing` cell, merging with existing stacks before empty
   slots, respecting sided rules (furnace side = fuel, top = input,
   bottom refuses input; brewing stand, composter, crafter,
   chiseled bookshelf each have their own table `[verify sided
   table per container]`). No container / cannot accept ⇒ nothing
   moves, no eject fallback (hoppers never eject into the world).
3. **Then pull**: if the cell above holds a container, pull one
   item from its first extractable slot (sided: furnace bottom =
   output, composter bottom = bone meal only when full, etc.).
   Push and pull can both happen in the same action tick — a full
   hopper above an empty chest both empties and refills, which is
   what makes chains run at full rate.
4. **Else collect**: with no container above, collect item entities
   whose position is in/above the hopper cell — whole stacks at
   once, checked every tick (even mid-cooldown `[verify]`), faster
   than container pulling; this is the mob-farm collector identity.
   A solid block above blocks collection; the suction box exact
   extents `[verify Mojang model]`.
5. **Chains**: hopper into hopper forms pipes; a receiving hopper's
   cooldown interaction decides chain throughput (vertical chains
   move one item per 8 ticks end-to-end once primed `[verify
   receiver-cooldown rule]` — pin before coding, sorters depend on
   it).

### 1.5 Locking (`enabled`)

Any redstone power (strength 1–15, direct neighbor signal; **no
quasi-connectivity** for hoppers `[verify]`) sets `enabled=false`
on neighbor update: push, pull, and collect all stop. The lock only
stops the hopper's **own** actions — another hopper below still
pulls out of a locked hopper, and droppers/hoppers still push into
it. That asymmetry is the item-sorter mechanism (comparator reads
fullness → torch re-locks after exactly one item drains); pin it as
an explicit negative so a naive "locked = sealed" implementation
cannot pass. Depowering does not reset the cooldown: an unlocked
hopper that was not cooling down acts on its next tick. Comparator
fullness uses the standard container formula (shared,
`dispenser.md` §1.5): 0 empty, 15 completely full — with only
5 slots the per-item signal steps are coarse, which sorters rely on.

## 2. Current ZaCraftntion behaviour

Nothing exists: no states, no item, no tiles (Faithful
`hopper_top` / `hopper_outside` / `hopper_inside` verified present
in both f32 and f64 clones, not bundled), no BE store, no container
GUI, no immediate neighbor-update seam, no per-tick active-BE set,
no comparator/analog channel. The pieces that do exist and matter:
`zc-sim` runs a real 20 TPS accumulator (the ticker's clock);
item-drop entities exist (`zc-entities`) as the collect target;
`BehaviorOutcome` already carries `drops` (spill channel) but
behavior cannot see entities or `zc-items`, so transfer execution
must live at the composition root like the dispenser executor.
`try_place` is one-cell, sneak-blind, and receives no clicked-face
context. The chest analysis designs the shared BE store (plain data
in `zc-world`, item keys not `ItemId`, spill centralised at edit
application, save section, replay hash); the furnace analysis
already demands the active-BE ticker this block also needs.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | No BE store / container GUI / save section (shared chest/dispenser/dropper/furnace) | blocker |
| 2 | No per-tick active-BE ticker: cooldown counting, next-tick retry, every-tick collect check (shared furnace/campfire) | blocker, identity |
| 3 | No transfer executor: push-then-pull order, slot-order (not random), merge order, sided insert/extract tables, no-eject negative | identity |
| 4 | No item-entity collection seam: behavior/root cannot query item drops in a cell; suction box unverified | identity |
| 5 | No immediate neighbor-update seam: `enabled` must flip in the update, and lock asymmetry (others still pull/push) must hold | high |
| 6 | No clicked-face placement arm (nozzle toward clicked block, never up) + sneak-bypass/use-on-block | high |
| 7 | No comparator / analog signal channel for fullness (sorter feedback loop) | medium |
| 8 | Chest absent ⇒ recipe unresolvable; creative-only until chest wave | medium |
| 9 | Funnel multi-box model (rim/taper/nozzle, cropped UVs, rotation by facing) — inset-box fake class if rushed | medium |
| 10 | Receiver-cooldown chain rule + failed-retry constants unverified | medium |
| 11 | Spill on every removal path (mine/explosion/setblock/fill) not centralised | high |
| 12 | Rename/lock NBT, trial-chamber generation, hopper minecart | low, deferred |

## 4. Plan (dependency-ordered)

1. **Shared container machine first** (chest wave): BE store
   kind-parameterised `{Chest, Dispenser, Dropper, Hopper, …}`,
   10 hopper states, GUI, spill, save, comparator hook. Hopper adds
   no new storage architecture.
2. **Active-BE ticker** in the composition root: registered set of
   ticking BEs (hopper, furnace, campfire), cooldown field in the
   BE, deterministic iteration order (replay hash must cover it).
   Decide set membership rules: always-ticking vs wake-on-change
   (Minecraft ticks every loaded hopper; wake-on-change is an
   optimisation that must not change observable timing).
3. **Transfer executor** at root: push (slot order, sided insert,
   merge-first) then pull (sided extract) else collect (item-drop
   query in suction box, whole stacks); 8-tick cooldown on any
   success; lock check only on the acting hopper. Pin receiver-
   cooldown and retry constants from decompiled/Wiki before coding.
4. **Placement + lock**: clicked-face nozzle arm in `try_place`
   (needs face context — shared with cocoa/lever/wall-torch),
   sneak-bypass, `enabled` flip on the immediate seam.
5. **Item + recipe + tiles**: stack-64 item, 5 iron + chest recipe
   (lands with chest), `hopper_top/outside/inside` tiles, funnel
   model in the multi-box wave (interim: registration only, no fake
   cube claimed as parity).
6. **Test matrix**: 8-tick rate (64 items = 512 ticks), push-then-
   pull same tick, full target = no move + no eject, slot order,
   sided furnace in/out, collect whole stack + solid-above blocks,
   lock stops own actions but neighbor still pulls/pushes in,
   depower mid-cooldown timing, chain throughput, comparator
   0/partial/15, spill on break/explosion, piston cannot move,
   nozzle never up, light passes through (filterLight 0 pin).

## 5. Deferred, with reasons

Hopper minecart (entity wave; different cooldown rules), sided-table
completeness for future containers (table grows per container wave),
rename/lock, trial-chamber generation, audio (hoppers are silent —
no sound to defer), Bedrock locking differences (Java is target).

## 6. Owner questions

1. Ticker architecture: always-tick every loaded hopper (Minecraft
   behaviour, hopper-lag included) vs wake-on-neighbor-change
   optimisation with identical observable timing? Affects furnace/
   campfire too — decide once for the active-BE set.
2. Land hopper in the same wave as chest (recipe resolves, pull/
   push proven against a real container immediately) or register
   states/item/tiles early under registration-first and wire the
   ticker later?
3. `--` criteria: recommended held until rate/order/lock-asymmetry/
   collect/comparator matrix passes; funnel model polish not
   required, GUI polish not required.
