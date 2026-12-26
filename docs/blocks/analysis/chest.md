# chest — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, texture, behavior, or
container GUI in `crates/`; only the BLOCK-LIST entry). Java Edition is
the target unless stated. Sources: PrismarineJS minecraft-data 26.1 +
1.21.11 `blocks.json`/`items.json`/`recipes.json` (local
`~/workspace/minecraft-data-ref/`, read directly), Minecraft Wiki
"Chest" (read 2026-12-26), and the current ZaCraftntion code cited
inline. No state/tile/item ids are claimed — allocation is the parent's
serialised job; this file states counts only (**24 states, 1 item**,
plus entity-model texture sheets, §3.7).

## 0. Verdict in one paragraph

The chest is not a wooden cube with a recipe; it is the programme's
first **27-slot container block entity** and its first **pairing
block**: two adjacent same-facing single chests become one 54-slot
large chest whose halves keep separate 27-slot inventories (breaking
one half spills only that half's rows and demotes the survivor), whose
GUI row order is fixed by the `left`/`right` type, and whose placement
obeys a sneak-sensitive merging algorithm (non-sneak tries left then
right neighbour; sneak only merges with the chest actually clicked).
None of the four systems it needs exist yet: (1) block-entity storage
in the world (the dispenser analysis already designed this — chest
should be its first or co-first consumer, kind-parameterised, not a
second store), (2) a container GUI with cursor stack and shift-click
transfers (`zc-ui` has a creative inventory screen only), (3) spill
on **every** removal path (mine, creative break, explosion, setblock,
fill, piston refusal) centralised at the edit-application layer, and
(4) entity-model rendering — a chest is not a textured cube: it is a
14/16-wide inset box with a hinged lid and latch drawn from an entity
texture sheet (`entity/chest/normal.png`, `normal_left.png`,
`normal_right.png`), none of which our tile-atlas mesher can express
today. The static row is trivial (2.5/2.5, axe-fastest but hand
harvests, map 13 WOOD, non-flammable, non-conductive, piston-immovable
in Java). Landing an inert 24-state row first would fake parity and
must not earn `--`; land it with the block-entity wave or not at all.

## 1. Minecraft spec

### 1.1 Identity and static properties

One block, 24 states: `facing` ∈ {north, south, west, east} × `type`
∈ {single, left, right} × `waterlogged` ∈ {false, true} (dump 26.1:
block 201, states 3987–4010, default 3988; 1.21.11: block 200, states
3786–3809; item stack 64 in both). Trapped chest (BLOCK-LIST 489) is
the identical 24-state layout plus redstone output while open; ender
chest (419) is 8 states (facing × waterlogged, no pairing). Copper
chests (~1100) repeat the layout per oxidation stage. The state
helper should therefore be kind-parameterised from day one
(`chest_state(kind, facing, type, waterlogged)`), exactly as the
dispenser analysis recommends for dispenser/dropper.

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 2.5 / 2.5 | dump + Wiki |
| Tool | `mineable/axe`, axe fastest, **no harvest gate** — hand breaks in 3.75 s and drops the chest plus contents | dump + Wiki |
| Transparent / light | transparent, `filterLight` 0, emission 0; functionally non-conductive (see below) | dump + Wiki |
| Collision / outline shape | inset box 1/16..15/16 on x/z, 0..14/16 on y (14×14×14); a paired half extends flush to the shared face on the connected side `[verify exact double-half extents against decompiled ChestBlock shapes]` | Wiki geometry |
| Map colour | 13 WOOD | Wiki |
| Sound | wood sound type; dedicated open/close sounds (volume 0.5, pitch 0.9–1.0, 16 blocks) | Wiki |
| Note-block instrument | bass | Wiki |
| Flammable | **no**, and does not catch fire from lava (lava can still ignite air beside it as if it were flammable) | Wiki |
| Fuel | 300 ticks (smelts 1.5 items) | Wiki |
| Piston | **immovable in Java** (has a block entity); push reaction Block. Bedrock moves it — explicitly not our target | Wiki |
| Redstone | non-conductor: does not relay strong power, dust does not point at it (trapped chest differs); comparator reads fullness (§1.6) | Wiki |
| Waterlogging | yes; water flows around it, contained water is a source in its cell | dump + Wiki |
| Tag | `guarded_by_piglins` (opening/mining angers piglins) | Wiki |
| Renewable | yes, crafting from any planks | Wiki |

Breaking times reproduce from hardness 2.5 with our mining formula:
hand `ceil(2.5·100/1) = 250` ticks (12.5 s at the no-correct-tool
rate is wrong — Minecraft hand time is 3.75 s = 75 ticks, i.e. the
harvestable rate `ceil(2.5·30/1) = 75`, because there is no harvest
gate); wooden axe `ceil(2.5·30/2) = 38` (1.9 s), stone axe 19
(0.95 s), iron 13 (0.65 s), diamond 10 (0.5 s), golden 7 (0.35 s) —
all matching the Wiki table. So the row is `ToolTag::Axe`,
`requires_correct_tool = false`, and no mining-code change is needed.
Anti-clone pin: this is the opposite gate from sandstone (any pickaxe
required) and from lapis (stone tier required) — a blanket
"wooden block needs axe" guard would break it.

### 1.2 Obtaining

- Crafting (dump-verified shaped 3×3 ring): **8 planks, any species,
  mixable per slot** (ingredient is the `#planks` tag; the dump
  expands it to 12 uniform-species recipes) → 1 chest. Our count
  model (`any_of: &[(PLANKS, 8)]`, table required) is equivalent.
- Natural generation in most structures (dungeons, strongholds,
  villages, pyramids, fortresses, end cities, mansions, shipwrecks,
  ocean ruins, buried treasure, outposts, bastions, ruined portals,
  ancient cities, trial chambers), usually with loot-table contents
  and sometimes pre-paired into a large chest; bonus chest near spawn
  is a world-creation option. All structure scope; none exists here.
- Mining drops the chest item **and spills every contained stack** as
  item entities. Contents never ride inside the dropped item (no
  shulker-style nesting). Explosion, fire (cannot burn, but lava/
  explosion destruction), creative break, `/setblock`, and `/fill`
  likewise spill contents `[verify explosion loot decay applies to
  contents, and whether creative break spills in JE — it does for
  containers generally; pin before coding]`.
- Ingredient in: hopper (5 iron + chest), trapped chest (tripwire
  hook + chest), shulker box (2 shells + chest), minecart with chest,
  boat/raft with chest (per species), copper chest (copper ingot +
  chest). None of those consumers exist yet; the chest item must
  simply exist so their recipes resolve when they land (wave-16
  guard class).

### 1.3 Placement, facing, and the pairing algorithm

- Facing is horizontal only, latch **toward the placing player**
  (opposite the player's horizontal look direction). There is no
  up/down facing. Our `facing_from_look` in
  `crates/zc-sim/src/interaction.rs` returns the dominant axis
  including vertical and in the look direction (piston/command-block
  convention) — chest needs the horizontal-opposite variant; do not
  clone either existing arm blindly (the dispenser analysis flagged
  the same trap from the other side).
- Pairing (Java): a newly placed chest merges with an adjacent
  **single** chest of the **same kind** (normal≠trapped≠copper
  stage) and **same facing**, on its left or right side relative to
  facing (never front/back/above/below), becoming `type=left/right`
  with the neighbour flipped to the opposite type. Order and sneak
  rules are observable and must be exact:
  1. **Not sneaking:** try the left neighbour first, then the right;
     merge with the first eligible single chest. This is how a chest
     placed between two singles chooses its partner.
  2. **Sneaking:** merge **only** with the chest that was clicked
     (the placement target block), and only if it is an eligible
     side neighbour; otherwise stay single. This is both the
     "two singles side by side" trick and the deliberate-attach
     trick, depending on what was clicked.
  3. A chest already in a pair never re-pairs; a third chest against
     a pair stays single. Different facing never merges.
- `type=left` means the connection is on the chest's left when viewed
  from behind the latch side (connected direction = facing rotated
  clockwise in Java's convention `[verify sign against decompiled
  ChestBlock.getConnectedDirection before encoding — getting it
  backwards swaps GUI row halves and the left/right textures]`).
- Placement into water sets `waterlogged=true`; the contained source
  flows out under normal fluid rules and breaking the chest leaves
  the water source behind (shared waterlogging convention, still
  unbuilt — leaves/roots carry dormant waterlogged states today).
- No support requirement: chests float, stack, and place against any
  face. Player-overlap refusal follows the normal placement rule
  with the inset shape.

### 1.4 Container semantics

- Single: 27 slots (3×9). Large: 54 slots (6×9) as **two separate
  27-slot inventories** presented as one screen; in Java the top
  three rows are the `left` half, the bottom three the `right` half,
  regardless of placement order (Bedrock differs — not our target).
  Opening either half opens the same screen.
- Stack rules are ordinary inventory rules: merge into same-item
  stacks up to the item's max stack (64/16/1 by item), shift-click
  transfers between chest and player inventory/hotbar, drag splits,
  shift-double-click in Java moves all stacks of the clicked type
  that fit. Cursor stack survives screen close by returning to the
  player inventory or dropping `[verify vanilla cursor-on-close]`.
- Breaking one half of a large chest spills **only that half's**
  27 slots; the survivor demotes to `type=single` keeping its rows.
  This is the strongest argument that contents live per-cell in the
  block-entity store, never as one merged 54-slot entry keyed to a
  "primary" half.
- Automation sees a large chest as one 54-slot container: hoppers
  insert/extract across both halves, droppers insert into either
  half, comparators read combined fullness identically from either
  half (§1.6). Dispensers do **not** insert (they eject in front).
- Rename (anvil custom name before placing, or `/data`) labels the
  GUI; a named half names the whole large chest, both named → the
  northernmost/westernmost half wins. `lock` NBT gates opening on a
  held-item predicate. Both deferred (§5), but the block-entity
  record should reserve optional name/lock fields now so save format
  does not churn later.
- Loot-table contents (structure chests) materialise on first open;
  the BE carries loot table + seed until then. Deferred with
  structures, same field-reservation argument.

### 1.5 Opening, lid, obstruction

- Right-click (use) opens instead of placing; sneak-use places
  against the chest. Opening is refused if a **conductive** (redstone
  conductor) block sits directly above the chest — for a large chest,
  above either half `[verify]` — while glass, ice, bottom slabs,
  stairs, and another chest above do not block (the lid phases
  through). A cat sitting on top blocks opening (entity scope).
  Players can open while hurt/burning; there is no reach exception.
- The lid animates open/close driven by viewer count in the block
  entity (open count, lid angle 0..1, creak timing); trapped chest
  redstone output is `min(openers, 15)`-style signal while open —
  that belongs to the trapped-chest analysis, but the open-count
  field is shared BE state and should be designed once.
- Our redstone conductor predicate (`is_redstone_conductor` in
  `crates/zc-behavior/src/redstone.rs`, opaque full cube minus
  exclusion list) is exactly the obstruction test's shape; the chest
  itself must **not** satisfy it (opacity 0 / NonFull shape keeps it
  out — pin with a test, because a future "opaque cube" shortcut for
  the row would silently make chests conductive, block the chest
  below from opening, and relay strong power).

### 1.6 Comparator and neighbours

- Comparator fullness (standard container signal): average slot
  fullness `Σ count/max_stack / slots` over 27 or 54 slots; signal
  `0` if empty, else `floor(fullness · 14) + 1`. Readable through
  one opaque block behind the chest. No comparator exists yet; the
  formula is recorded so the BE design exposes contents read-only.
- Neighbour updates do not re-pair chests: pairing is a placement-time
  decision stored in `type`. A pair whose partner is replaced by
  setblock/fill/explosion demotes the survivor to single in the same
  edit application (immediate, not a scheduled tick — a one-tick
  orphan `left`/`right` state is observable via GUI rows, comparator,
  and texture). This is the same immediate-update seam the dispenser,
  sponge, and bed analyses demand; chest demotion and spill are two
  more consumers of it.
- Observer detects lid open/close as a block update `[verify]`;
  sculk hears opening. Deferred consumers, recorded not faked.

## 2. Current ZaCraftntion state

### 2.1 Absent, with useful precedents

No chest/trapped/ender/copper chest, hopper, comparator, or container
GUI exists. What exists and should be reused, not cloned:

- **Block-entity design already written:** `docs/blocks/analysis/
  dispenser.md` §3 specifies the store (plain-data enum in
  `zc-world`, item keys not `ItemId` because world/behavior/save
  cannot depend on `zc-items`, entry-iff-container-state invariant,
  spill at edit application, tagged save section, replay hash
  inclusion). Chest needs the identical store with a 27-slot variant;
  building two stores, or a chest-only `HashMap` in the viewer like
  command-block text (`crates/zc-render/examples/viewer.rs`), would
  strand save/replay/terrain/spill exactly as that analysis warns.
- **Item stack + inventory:** `ItemStack { item, count, damage }` and
  36-slot merge-first `Inventory` in `zc-items` are the transfer
  semantics; but `zc-sim`/`zc-behavior`/`zc-world` have no items
  dependency, so container contents in the world must be plain data
  (`item_key: String, count: u8, damage: u16`) converted at the
  composition root — the dependency wall decides the architecture.
- **Placement context:** `try_place` (`zc-sim/src/interaction.rs`)
  already special-cases lever toggle-before-place, command/piston
  facing, log axis from clicked face, persistent leaves, sapling/
  plant/wheat support gates — but it returns **one** `BlockEdit`,
  does not receive sneak state or the clicked block's identity as
  pairing input, and `step_interaction` collapses outcomes to a
  single edit. Pairing needs: sneak flag, clicked pos/state, and a
  two-edit outcome (new chest + neighbour type flip). The bed
  analysis needs the same multi-edit placement shape; design once.
- **Shapes:** `BlockShape::NonFull` with per-state extents duplicated
  in `zc-meshing` (`non_full_extents`) and `zc-physics`
  (`non_full_shape`) — chest extents (inset, type-dependent) must be
  added to both, and the duplication is already a drift risk (farmland
  exists in meshing's table; check physics parity when adding chest).
  Fallback extents are a centred 8/16 cube: a chest row landed
  without extents would collide/target/render wrong while looking
  plausible in tests that don't name it.
- **Meshing/render:** the mesher emits axis-aligned boxes with one
  atlas tile per face (`tile_for_face`). A chest needs a multi-box
  model (body + lid + latch) with entity-sheet UVs and lid rotation
  by BE open angle — there is no entity-model path for blocks, no
  per-block dynamic geometry, and the Faithful sparse clones on disk
  contain block textures only (no `entity/chest/*` sheets bundled).
  A cube with plank tiles would be a fake; the honest interim is
  inset-box geometry with composite tiles documented as placeholder,
  or deferring the block until the model path exists (owner call §6).
- **Save:** `ZCSAVE01` v1 tagged sections with a command-block
  section precedent (`CommandBlockSave`, bounded counts, sorted
  deterministic encoding). No container section, no player-inventory
  persistence yet (Survival inventory is viewer state), so a chest
  GUI that moves items between a persisted chest and an unpersisted
  player inventory can duplicate/lose items across save/load —
  sequence the work so both sides persist together or neither does.
- **UI:** `zc-ui` screens are None/Pause/Inventory(creative)/Settings/
  Death/Help, registry-only dependency, no cursor stack, no
  container screen, no slot-click action model for survival
  transfers. Container screen takes plain slot views in, emits
  actions out; root applies transfers (dispenser analysis §3.5).

### 2.3 Recipe and item readiness

Planks group (`PLANKS`, 10 species) and `any_of` summed consumption
exist, so `8 planks → chest` is representable today the moment the
item row lands; `fuel_block(..., 300)` gives the fuel value. The
wave-16 guard (every recipe key resolves to an item) will cover the
chest recipe automatically; extend it to container-kind states having
item rows when the kind table lands.

## 3. Architecture plan (dependency-ordered)

Owner decisions first (§6); the plan assumes: shared block-entity
store with dispenser, chest lands in that wave, model path decided
before allocation.

1. **Block-entity store (`zc-world`), shared.** Per dispenser §3.1:
   `block_entities: HashMap<BlockPos, BlockEntity>`, plain-data enum
   with `Container { kind, slots: Vec<Option<ContainerSlot>>,
   custom_name: Option<String>, lock: Option<String>,
   loot: Option<(String, u64)> }` where slot count is kind-derived
   (chest 27, dispenser/dropper 9, furnace 3 later) — a `Vec` or
   fixed-max array is an owner-visible choice; fixed `[Option<_>; 27]`
   wastes dispenser memory, `Vec` invites length bugs, so validate
   length against kind on every load/mutation. Invariants: entry iff
   container-kind state at pos; `World::set_block` returns the
   evicted entry so no path orphans contents; chunk insert/remove
   carries entries; snapshot/replay hash includes the store.
2. **Registry rows.** 24 appended states, kind-parameterised helpers
   `chest_state(kind, facing, type, waterlogged)`, `is_chest`,
   `chest_facing/type/waterlogged`, `chest_partner_offset(state)`.
   Keys in the established style (e.g. `zc:chest_<facing>_<type>` with
   waterlogged suffix — pick once, document; save palette stores
   keys, so renaming later is a migration). Props: hardness 2.5,
   blast 2.5, map 13, `SoundGroup::Wood`, `ToolTag::Axe`,
   `requires_correct_tool = false`, `push: PushReaction::Block`,
   opacity 0, `face_occlusion: NONE`, `BlockShape::NonFull`,
   `has_collision = true`, spawn surface true, sight-opaque false,
   not flammable (0/0), no random tick, drop `zc:chest`. Item row
   `fuel_block("zc:chest", default_state, 300)`; creative inventory
   shows exactly one entry (semantic variant hiding, not a raw-id
   list). Recipe `any_of PLANKS ×8`, table required.
3. **Placement + pairing (`zc-sim`).** Extend placement context with
   sneak flag and clicked pos/state; outcome carries `Vec<BlockEdit>`
   (beds need this too). Algorithm: facing = horizontal opposite of
   look; candidate neighbours left-then-right (non-sneak) or clicked
   chest only (sneak); eligible = same kind, same facing,
   `type=single`; on merge emit both edits atomically (new chest
   typed, neighbour flipped) and create the new BE empty; the
   neighbour's contents are untouched. Waterlogged from replaced
   water source. Refusals (overlap, unloaded neighbour chunk) must
   not half-pair: if the partner cell is in an unloaded chunk, place
   single `[verify JE behaviour at chunk borders]`.
4. **Removal, demotion, spill (edit-application layer).** Every path
   that removes a chest cell — survival mine, creative break,
   explosion, setblock/fill, structure/terrain overwrite — goes
   through one hook: evict BE, spill its 27 stacks as item drops
   (velocity/damage-aware `spawn_item_drop` extension, shared with
   dispenser), demote a surviving partner to single in the same
   batch. Piston push/pull refuses (push Block) so contents never
   move; sticky-piston and explosion knockback likewise. GUI open on
   a chest that is removed closes the screen and returns cursor.
5. **Container GUI + transfers (`zc-ui` + root).** Screen parameterised
   by rows (3 single / 6 large) taking plain slot views (container +
   36 player) and emitting click/shift-click/drag actions; root
   applies `ItemStack` merge semantics, max-stack from item def,
   cursor stack owned by root. Right-click chest opens (sneak
   bypasses to placement); obstruction check (conductor above either
   half, cat later) refuses with no state change; open/close updates
   BE open count for lid animation and trapped-chest signal later.
   Distance/line-of-sight auto-close `[verify JE rules]`.
6. **Save / replay.** New tagged section: per entry pos + kind + 27
   slots (item key, count, damage) + optional name/lock/loot,
   bounded like the command section, sorted for determinism. Load
   validates pos in world, chest state at pos, slot count = kind,
   count ≥ 1; unknown item keys preserved verbatim (placeholder
   philosophy), never silently dropped. Pairing `type` is block
   state, already saved via palette; load must not re-pair or demote
   (a saved pair with one half in an unloaded chunk stays typed).
   Replay hash includes store; lid angle/open count are derived/
   transient and excluded.
7. **Model + textures (`zc-meshing`/`zc-render`).** Honest options:
   (a) block-entity renderer path — dynamic per-chest geometry
   (body/lid/latch boxes, lid rotation from BE angle) sampling
   Faithful entity sheets `normal`/`normal_left`/`normal_right`
   (+ trapped/ender/copper/Christmas variants later), excluded from
   section meshes; (b) interim inset-box in section mesh with
   composite atlas tiles cut from the sheets, documented placeholder,
   no lid animation. Either way: extents in both meshing and physics
   tables, no face culling against neighbours (inset shape), AO/
   lighting sampled like other NonFull boxes. Atlas budget: option
   (b) costs ~6 tiles; option (a) costs 0 atlas tiles but needs a
   new render pass — the atlas-overflow pressure from the bed
   analysis argues for (a) if beds/chests/signs share it.
8. **Consumers, gated honestly.** Comparator fullness when comparator
   lands (formula §1.6, combined 54, through-block read); hopper/
   dropper transfer across both halves when they land; trapped chest
   as kind + open-count signal; ender chest as kind + per-player
   inventory (separate store, not per-cell contents); copper chests
   as kinds + oxidation; piglin anger, cat obstruction, copper-golem
   sorting, loot-table materialisation, rename/lock — each with its
   system, recorded here so none is silently assumed.

## 4. Exact tests to pin

- State helpers round-trip all 24 (facing × type × waterlogged);
  default state is single/north/dry; creative entries grow by 1.
- Props: 2.5/2.5, map 13, axe tag, hand harvests (75 ticks, drops
  chest + contents), wooden axe 38 ticks, push Block (piston line
  refuses, sticky pull refuses), opacity 0, not a redstone conductor,
  not flammable, fuel 300, recipe 8 mixed-species planks crafts,
  7 planks refuses.
- Pairing matrix: non-sneak merges left before right between two
  singles; sneak merges only clicked; sneak elsewhere stays single;
  different facing/kind/already-paired never merges; front/back/
  above/below never merges; third chest against a pair stays single;
  neighbour contents unchanged by pairing; unloaded partner chunk
  places single without corrupting the neighbour.
- Large-chest rows: left half = top 27, right half = bottom 27 in
  GUI view from either half; break left spills top rows only and
  demotes right; break right spills bottom rows only; explosion/
  setblock/fill/creative paths spill + demote identically.
- Transfers: merge-first to max stack (64/16/1 items), shift-click
  both directions with partial fit, cursor return on close, open
  refused under conductor above (either half), allowed under glass/
  slab/chest; sneak-use places instead of opening.
- Waterlogged placement in source water; break leaves water;
  contained water flows; dry placement beside water does not flood
  the cell.
- Save/load round-trip: contents, damage, unknown item key preserved,
  name/lock/loot fields, pair typing preserved, orphan entry at
  non-chest pos rejected, slot-count mismatch rejected; replay hash
  changes with contents, not with lid angle.
- Geometry: extents inset 1/16, height 14/16, paired half flush on
  connected side; raycast targets the inset box (clicking the 1/16
  margin misses); neighbour faces not culled against chest.

## 5. Deferred, recorded not faked

Trapped/ender/copper chest kinds (same layout, separate analyses),
hopper/dropper/comparator consumers, loot-table generation and
structure chests, bonus chest, rename/lock enforcement, piglin
anger, cat obstruction, copper-golem sorting, Christmas textures
(Dec 24–26 date check), lid creak audio (no audio system), observer/
sculk open detection, shulker-box nesting rules (contents of a
shulker box inside a chest — needs per-stack data beyond
key/count/damage, the same wall suspicious stew hit), minecart/boat
with chest, donkey/mule/llama chest inventories.

## 6. Owner questions

1. Land chest inside the block-entity wave with dispenser/dropper
   (recommended — one store, one GUI, one spill hook) or chest first
   alone?
2. Model path: block-entity renderer with lid animation (0 atlas
   tiles, new pass, shared with beds/signs) vs interim inset-box
   composite tiles (~6 atlas tiles, no lid)?
3. `--` criteria: container + pairing + GUI + spill + save (recommended)
   vs holding for comparator/hopper/loot generation?
4. Slot storage shape: `Vec` validated by kind vs fixed 27-array for
   all containers?
5. Accept Wiki pairing/geometry constants now, or Mojang/decompiled
   pull first for left/right sign, double-half extents, and
   explosion/creative spill details flagged `[verify]` above?
