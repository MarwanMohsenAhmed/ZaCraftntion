# ender_chest — deep analysis

Status: studied; absent entirely (no states, item, tile, behaviour, or
GUI in `crates/`; only the BLOCK-LIST entry, line 419). Java Edition is
the target. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json`/`items.json` (local `~/workspace/minecraft-data-ref/`,
read directly), Minecraft Wiki "Ender Chest", and the current
ZaCraftntion code cited inline. No state/tile/item ids are claimed —
allocation is the parent's serialised job; this file states counts
only (**8 states, 1 item**, plus an entity-model texture sheet, §2).

## 0. Verdict in one paragraph

The ender chest is **not a container block with contents** — it is a
window onto a **per-player global 27-slot inventory** that lives in
player data, not in the block. Every ender chest in every dimension
opens the same private 27 slots for the player using it; breaking the
block spills nothing and loses nothing; death loses nothing; hoppers,
droppers, and comparators deliberately cannot touch it. That inverts
the chest design (`chest.md`): there is no per-position inventory to
store in a block entity (the Java block entity holds only lid
animation / open-viewer count), no pairing, no spill path, and no
analog output. What it needs instead is (1) a **player-data inventory
section in the save** keyed per player, (2) the shared container GUI
+ use-on-block seam, (3) entity-model rendering (14/16 inset box,
hinged lid, latch, portal particles, light 7), and (4) a Silk-Touch
loot branch (itself with Silk, **8 obsidian** without — by hand too).
Landing an inert 8-state cube would fake the one thing the block is
for; if registration-first lands it early (the barrel precedent), it
must be labelled inert and must not earn `--`.

## 1. Minecraft spec (Java)

Dump-verified identical in 26.1 (block id 400, states 9575–9582,
default 9576) and 1.21.11 (block id 399, states 9374–9381):

- **8 states**: `facing` ∈ {north, south, west, east} × `waterlogged`
  ∈ {false, true}. No `type` — ender chests **never pair** into a
  double chest; two adjacent ender chests stay two windows onto the
  same per-player inventory (negative pinned against the chest
  family's pairing algorithm). Item stack 64.
- **Hardness 22.5, blast resistance 600** — exactly half of obsidian
  on both axes (50 / 1200). Clone trap: copying the obsidian row
  doubles both. 600 still shrugs off TNT/creeper blasts in practice,
  but the **ender dragon destroys ender chests** despite the obsidian
  shell (not on the dragon-immune list) [consumer absent here].
- **Tool: `mineable/pickaxe`, pickaxe fastest, NO harvest gate.**
  Mined by hand or any tool it still drops (see loot below) — unlike
  obsidian, which needs diamond tier to drop at all. Breaking times
  at the harvestable rate: hand `ceil(22.5·30/1)` = 675 ticks
  (33.75 s), wooden pickaxe 338 (16.9 s), stone 169, iron 113,
  diamond 85 (4.25 s), netherite 75 (3.75 s) [verify netherite speed
  9 in our tier table when it lands; we have no netherite tools yet].
  Row shape: `ToolTag::Pickaxe`, `requires_correct_tool = false`,
  and crucially **no diamond `tool_tier`** — the obsidian arm
  (`builtin.rs` `"zc:obsidian"`: blast 1200, map 29,
  `ToolTier::Diamond`, requires-correct, push Block) is the wrong
  template on three of its five fields.
- **Emission 7, `filterLight` 0.** It glows like a dim lamp (dump
  `emitLight 7`) while its inset shape lets light pass around it.
  Second clone trap: an opaque-cube host would set opacity 15 and
  seal light; the chest-family row is transparent (opacity 0) +
  emission 7. No other chest emits light.
- **Loot: Silk Touch → itself; anything else → 8 obsidian, no eye
  back.** Dump `drops: [322]` names only the silk item; the
  8-obsidian branch is the normal survival outcome and applies even
  bare-handed (the eye of ender is destroyed — that loss is the
  block's relocation cost and the reason Silk Touch is effectively
  mandatory for carrying one). Explosion drop follows the normal
  decay rule on the 8 obsidian [verify no special-casing]. Contents
  are never part of loot — they are not in the block.
- **Shape**: chest-family inset box, 1/16..15/16 on x/z, 0..14/16 on
  y (14×14×14), hinged lid + latch, facing-rotated. Not a full cube:
  collision, outline, and face occlusion all follow the inset box.
- **Map colour**: COLOR_BLACK family (29 in our table, same as
  obsidian) [verify against map-colour table at landing].
  **Sound**: stone-type placement/break [verify], plus dedicated
  open/close sounds. **Note-block instrument**: bass [verify — no
  instrument field exists yet]. Not flammable, not fuel.
- **Piston: immovable** (push reaction Block, like every block
  entity in Java) — cannot be pushed or pulled, sticky included.
- **Redstone: non-conductor, and a deliberate automation dead end.**
  No comparator output (reads 0 regardless of contents — there is no
  world-side contents to read), hoppers/droppers cannot insert or
  extract. These negatives are the identity, not missing features:
  automation must never be wired to it when those systems land.
- **Opening rules**: right-click opens the **user's own** 27 slots —
  the same 27 from any ender chest, any dimension, forever; contents
  survive the player's death and the block's destruction. Blocked
  like a chest when a solid block sits directly above (lid cannot
  open) [verify cat/ocelot-on-top blocking applies as for chests].
  Opening/mining angers piglins (`guarded_by_piglins` tag) [consumer
  absent]. Portal particles drift from it; the lid animates while
  any viewer has it open.
- **Recipe (shaped 3×3)**: 8 obsidian ring + 1 **eye of ender**
  centre → 1 ender chest. The eye is the real gate: ender pearl +
  blaze powder, neither item nor either mob/drop chain exists here.
- **Generation**: End city treasure rooms (beside a normal chest).
  No End dimension or structures here — crafting is the only source
  until then. Renewable only through the eye supply chain.

## 2. ZaCraftntion today

- **Absent entirely**: `grep ender_chest crates/` is empty — no
  state, item, tile, recipe, or behaviour. Obsidian exists (state
  35, item, tile); eye of ender / ender pearl / blaze powder do not.
- **No per-player inventory exists to open.** `zc-items` has the
  36-slot player `Inventory` (`crates/zc-items/src/lib.rs:832`), but
  there is no second 27-slot store, no player identity concept
  (single local player), and the save's player section
  (`crates/zc-save/src/codec.rs:500ff`) persists position/health/
  hotbar keys only — Survival inventory itself is not yet persisted,
  let alone an ender inventory. The ender inventory is therefore a
  **save-format + player-data** feature first and a block second:
  it must survive block removal, death, dimension change, and
  save/load, and be keyed per player even if v1 has one player
  (retro-keying after multiplayer/replay would corrupt saves — the
  same raw-id lesson as the VN save bug).
- **No container GUI, no use-on-block seam.** `zc-ui` has a creative
  inventory screen only; `try_place`
  (`crates/zc-sim/src/interaction.rs:70`) places blocks and
  hard-codes the lever toggle — right-clicking a placed block to
  open it is inexpressible. Shared blockers with chest/barrel/
  workstations; the ender chest should ride that wave, not precede
  it. Barrel (state 872) already landed as an inert opaque cube —
  the registration-first precedent — but a barrel cube at least
  looks like storage; an ender cube that opens nothing and glows
  wrong would be a worse fake. Owner call (§4).
- **No entity-model rendering.** The tile-atlas mesher draws cubes
  and inset boxes with stretched UVs (torch/lantern/lever class).
  The ender chest needs the chest family's hinged-lid model from an
  **entity texture sheet** (`entity/chest/ender.png`) — and the
  Faithful sparse clones contain only `textures/block/`, so the
  sheet is **not on disk** in f32 or f64 (verified: no `*chest*` or
  `*ender*` files under `~/workspace/faithful-ref/`). Sourcing the
  entity sheet (licence/credit rules already recorded for Faithful)
  is a prerequisite, shared with chest/trapped/copper chests.
  Interim inset box + obsidian-ish tile would be the lever fake
  class; do not present it as the model.
- **Loot branch unrepresentable**: `resolve_loot`
  (`crates/zc-items/src/lib.rs:954`) has no enchantment context, so
  "silk → itself, else 8 obsidian" cannot be expressed. Honest
  interim if the row lands early: drop 8 obsidian unconditionally
  (the common survival case) with the silk branch named as deferred
  — never self-drop, which would hand out free relocation Minecraft
  charges an eye for. Multi-item loot (8× one item) must be checked
  against the loot schema at landing.
- **Emission 7 is expressible** (emissive rows exist, e.g.
  crying_obsidian emission 10), but the combination emission 7 +
  opacity 0 + NonFull inset + push Block + no-gate pickaxe is a new
  arm, not a clone of `emissive_cube` (opaque, pickaxe-gated) or the
  barrel/workstation arm (blast 2.5, map 13, Wood sound — all wrong
  here). `spawn_surface` must be cleared explicitly (inset top is
  not a spawn surface; light 7 also suppresses hostile spawns on
  it). Conductor derivation keys on Opaque layer, so a NonFull/
  transparent row is automatically non-conducting — correct.
- **Facing placement**: sim has clicked-face/look orientation for
  pistons/command blocks; chest-family facing (toward the placer,
  horizontal only) rides the placement-context seam. Waterlogged
  states ride the shared append-only waterlogging decision — 8
  states recommended (allocate waterlogged now; retrofitting
  shifts nothing but strands dry-only rows).

## 3. Plan (dependency-ordered)

1. **Player-data ender inventory**: 27-slot store keyed by player
   identity in the save player section (save v2), independent of any
   block position; persists across death/dimension/reload; replay
   hash includes it. Pin tests: put item via chest A, read via
   chest B; break both, contents intact; die, contents intact.
2. **Container GUI + use-on-block seam** (shared chest wave):
   right-click opens, lid-blocked check (solid above), sneak-bypass
   places against it instead of opening, cursor stack + shift-click.
3. **Row allocation**: 8 states (facing × waterlogged), 1 item;
   hardness 22.5 / blast 600 / emission 7 / opacity 0 / NonFull /
   push Block / map 29 / pickaxe-fastest no gate / spawn_surface
   false. Pin the anti-clone values against obsidian (50/1200/
   diamond-gated) and barrel (2.5/13/Wood) in tests.
4. **Loot**: interim 8 obsidian; silk branch when enchantment
   context lands. Never spill contents on any removal path
   (mine/explosion/setblock/fill) — there is nothing to spill;
   pin that as a negative test so the chest spill centralisation
   does not "helpfully" add one.
5. **Model + texture**: source Faithful `entity/chest/ender.png`
   (32x/64x) with credit; hinged lid + latch geometry shared with
   chest family, lid angle from open-viewer count (the only block
   entity state this block needs — animation, not contents);
   portal particles when the particle system lands; open/close
   sounds with the audio wave.
6. **Recipe + feedstock**: eye of ender item chain (ender pearl +
   blaze powder) before the recipe can resolve; until then
   creative-only. End-city generation with structures/dimensions.
7. **Negatives pinned for later systems**: hopper/dropper/comparator
   must refuse it; piglin `guarded_by_piglins` when piglins land;
   dragon-destroys when the dragon lands.

`--` held until: per-player inventory + GUI open/close + loot branch
(silk or named interim) + model all land and the §3.1 pins pass.
Registration alone (barrel-style inert row) is study-complete but
not parity.

## 4. Owner questions

- Land an inert 8-state row now under registration-first (barrel
  precedent), or hold the whole block for the container wave so the
  first ender chest a player places actually opens? Recommendation:
  hold — unlike barrel, its identity is entirely the opening.
- Ender inventory keyed per player from day one (future-proof,
  slightly more save work) vs single global store for the
  single-player present? Recommendation: per-player key now.
- Interim loot 8-obsidian-always (honest common case) vs no drop
  until Silk Touch exists? Recommendation: 8 obsidian.
