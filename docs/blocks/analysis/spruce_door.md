# spruce_door — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behavior in
`crates/` — `grep -rn door crates/` returns nothing; only the unmarked
BLOCK-LIST entry at line 665). Java Edition is the target. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`/`items.json`
(local `~/workspace/minecraft-data-ref/`, read directly), Minecraft Wiki
"Door", the sibling family analysis `oak_door.md` (read in full; the
structural machinery is shared and not re-derived here), and the current
ZaCraftntion code cited inline. No state/tile/item ids are claimed —
allocation is the parent's serialised job; this file states counts only
(**64 states**, **1 item**, **2 tiles**).

## 0. Verdict in one paragraph

Spruce door is oak door with a different skin and three data deltas —
which is exactly why it is dangerous: every structural system it needs
(atomic two-cell placement/removal, state-derived 3/16 panel geometry
shared by meshing/collision/raycast, use-on-block toggle with sneak
bypass, immediate neighbour-update redstone) is still absent, so there
is nothing to clone but a plan. It must land as a **row in the
`DOOR_TYPES` descriptor** proposed in `oak_door.md` §3.1, never as its
own code path, and never as an inert cube. The spruce-specific traps
are all in the data row: map colour **34** (not oak's 13), recipe from
**spruce planks only** (not the `PLANKS` any-of group), fuel **200**
(not planks' 300), and tiles that are **fully opaque** (no window
cutout — unlike oak, the Faithful spruce tiles are plain RGB with no
alpha channel), while `filterLight` stays **0** anyway. Recommended
landing: prove the machinery on oak's 64 states first, then spruce (and
the other overworld wooden doors) as descriptor rows in the same or the
next wave; spruce adds zero new systems.

## 1. Minecraft spec

### 1.1 Identity and states (dump-verified)

26.1 block **646** (1.21.11: 644), states 14060–14123, default 14071;
item **782** (1.21.11: 781), stack 64. Identical shape in both dumps
and identical to oak door: five properties — `facing`
(north/south/west/east), `half` (upper/lower), `hinge` (left/right),
`open` (bool), `powered` (bool) — 4 × 2 × 2 × 2 × 2 = **64 states**.
Default: facing=north, half=lower, hinge=left, open=false,
powered=false. The two halves always agree except `half`. No
`waterlogged` property in Java; placing into water displaces both
cells (air pocket), fluids flow around and never wash it away.

### 1.2 Static properties (spruce deltas vs oak in bold)

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 3.0 / 3.0 | dump |
| Tool | axe-effective (`mineable/axe`); hand harvests, no harvest gate | dump + Wiki |
| Transparent / light | transparent, `filterLight` 0, emission 0 — full light passes both halves, open or closed, **despite the solid-looking texture** | dump |
| Shape | panel 3/16 thick, full width/height per half; rest of cell walk-through | Wiki |
| Map colour | **34** (spruce wood tone; matches our `zc:spruce_planks` arm in `crates/zc-registry/src/builtin.rs`) [verify against Mojang data before coding — oak door is 13, do not clone it] | family pattern |
| Sound | wood sound type; dedicated door open/close events audible to 16 blocks | Wiki |
| Flammable | yes [verify ignite/burn odds; planks are 5/20] | Wiki |
| Piston | push reaction **Destroy**: pushed ⇒ breaks and drops one item; pulled ⇒ nothing; block pushed into its space breaks it | Wiki |
| Fuel | 200 ticks (smelts exactly 1 item) — overworld wooden doors; **not** planks' 300 | Wiki |
| Item | stack 64, one item | dump |
| Block entity | none | — |
| Spawn surface | false, but mobs can spawn in a door-occupied cell | Wiki |
| Hand-openable | **yes** (wooden door; iron is the exception) | Wiki |
| Comparator / instrument | no comparator signal; note-block instrument [verify — wood suggests bass] | — |

Mining arithmetic with our formula: hand = ceil(3.0×30/1) = 90 ticks;
wooden axe (2) = 45; iron axe (6) = 15; diamond axe (8) = 12.

### 1.3 Obtaining

- Crafting: **6 spruce planks**, 2-wide × 3-tall shaped pattern →
  **3 spruce doors**, crafting table required. Species-exact: mixed
  planks do not craft, and oak planks craft oak doors, never spruce.
  Our recipe model expresses this as spruce_planks ×6 → spruce_door ×3,
  `needs_table: true`; shaped-pattern exactness is the same recorded
  deviation as other shaped recipes until the crafting grid exists.
  **Clone trap:** do not wire the `PLANKS` any-of group here — that is
  the oak-slab species-leak class of bug, and spruce is where it would
  first become visible.
- Generation: taiga villages (spruce is the taiga-village door)
  [verify exact structure list]. No structures exist yet; record only.
- Loot: breaking either half drops **exactly one** door item and
  removes the partner silently; creative break drops nothing, removes
  both; explosion one drop total [verify decay applies once]; lone
  upper half drops nothing, lone lower drops the door. Fortune/Silk
  Touch do not change door drops [verify].

### 1.4 Placement, opening, redstone (shared with oak — summary)

Full treatment in `oak_door.md` §1.4–1.6; the spruce-relevant facts:

- Atomic two cells (lower + upper), both replaceable, sturdy full top
  face below the lower half (farmland does not support); failure
  places and consumes nothing.
- `facing` = player's horizontal facing; closed panel sits on the
  opposite side of the cell. `hinge` solver: double-door pairing first
  (any material pairs since 1.21 — **spruce beside oak forms a working
  double door**, handles meeting in the middle), then adjacent-solid
  majority, then Java aim-point tiebreak via `RaycastHit.hit_point`.
- Hand use toggles `open` on either half, both halves flip; sneaking
  places against it instead (sneak bypass). Villagers/vindicators/
  piglins open wooden doors; zombies break them on Hard — no mob AI
  exists; the descriptor's `hand_openable` flag is the query point.
- Redstone is **immediate neighbour-update**, signal read at either
  half, edge-latched: rise ⇒ `powered=open=true`, fall ⇒
  `powered=open=false`; hand-toggle while powered works and does not
  change `powered`, and the door stays as left until the signal next
  changes. A delay-1 scheduled door is observably wrong (button
  pulses, double-door sync).
- Support loss or removal of either half by any path removes the
  whole door immediately with exactly one survival drop; fire burning
  away either half removes both with no drop [verify].

### 1.5 Textures

Faithful tiles verified present in both sparse clones:
`spruce_door_top.png` / `spruce_door_bottom.png`, 32×32 in f32 and
64×64 in f64, single-frame (no `.mcmeta` animation). **Both are fully
opaque** (RGB/colormap, no alpha channel) — the spruce door has no
window panes, unlike oak's cutout top tile. Consequences: the mesher
may use the opaque layer for spruce where oak needs cutout, but the
descriptor should carry the layer per row rather than hard-coding
"doors are cutout"; and `filterLight 0` must not be "corrected" to 15
because the texture looks solid — light passing through a closed
spruce door is correct Java behaviour. Edge (3/16 side) faces reuse
the same tile cropped [verify vanilla edge UV]; hinge=right must not
mirror the handle to the wrong side — visual verdict on Marwan's run,
both packs.

## 2. ZaCraftntion today — gap table

| Area | Minecraft | ZaCraftntion now | Gap |
|---|---|---|---|
| States/item/tiles | 64 states, stack-64 item, 2 Faithful tiles (both packs verified) | absent; no door rows anywhere in `crates/` | descriptor row, §3.1 |
| Feedstock | spruce planks craft it | `zc:spruce_planks` exists (builtin.rs, map 34, fuel 300 item row in zc-items) | recipe row only |
| Shape | 3/16 panel, AABB from facing/hinge/open | `BlockShape::NonFull` extents are duplicated hand tables in `zc-meshing` and `zc-physics` with centred 8/16 fallback | one shared `door_panel_extents`; kill drift class |
| Placement | atomic two cells + sturdy support + hinge solver | `try_place` one cell, one `BlockEdit`, no support predicate, no sneak | two-edit outcome + sturdy-face predicate |
| Use toggle | right-click either half; sneak bypass | lever toggle hard-coded in `try_place`; no general use-on-block | generalise use seam (lever/door/bed/container) |
| Redstone | immediate, either half, edge-latched | `neighbor_changed` schedule-only | immediate-update seam + door arm |
| Removal | partner cleanup + exactly one drop, every path | break paths set one cell to air; per-cell schema loot | centralised edit application; drop on lower half only |
| Piston | Destroy on push, immune to pull | `PushReaction::Destroy` exists, piston maps to Poppable; two-cell pop untested | pin with tests, exactly one drop |
| Recipe/fuel | 6 spruce planks → 3, table; fuel 200 | recipe model + `fuel_block` helper exist | data rows; species-exact, no `PLANKS` group |
| Sound | wood type + open/close events to 16 blocks | `SoundGroup::Wood` exists; no audio engine | record events; no-op until audio |
| Creative inventory | one entry | items-not-states filter with hard-coded variant hiding | hide 63 of 64 states |
| Save/replay | states persist as-is | palette-by-key save v1; five-property keys or save v2 | shared key decision with beds/note block |

Props-arm hazards specific to this row: the generic `_planks` arm in
`builtin.rs` (blast 3.0, per-species map table, ignite 5/burn 20) must
not be what a `zc:spruce_door` key falls into, and the spruce-log
prefix arms (`key.starts_with("zc:spruce_log")`) must not capture it —
door props come from the descriptor, with arm ordering asserted by a
guard test (wave-23 lesson: silent arm loss/shadowing is this
codebase's recurring failure).

## 3. Implementation plan (dependency order)

1. **Descriptor row (zc-registry):** one `DOOR_TYPES` row — name,
   hand_openable=true, fuel 200, map 34, `SoundGroup::Wood`,
   flammability [verify], axe tool, no harvest gate, tile pair,
   opaque layer. Land after/with oak's machinery wave; spruce itself
   is data, not code. State-key encoding decided once with
   beds/note block before allocating any door's 64 states.
2. **Shared panel geometry:** `door_panel_extents(facing, hinge, open)`
   consumed verbatim by meshing, physics collision, and raycast;
   screenshot matrix (4 facing × 2 hinge × open/closed) against
   Minecraft before trusting hinge signs.
3. **Two-cell placement/removal (zc-sim + edit application):**
   validate both cells + sturdy support + hinge solver (incl.
   spruce-beside-oak double-door case), consume one item on success
   only; centralised partner cleanup + at-most-one drop on every
   removal path (mine either half, creative, support loss, piston
   push/pull, explosion, setblock/fill, world-top refusal).
4. **Use toggle + sneak bypass:** general use-on-block dispatch;
   hand toggle flips `open` both halves, never touches `powered`.
5. **Redstone arm (zc-behavior):** immediate neighbour update, signal
   at lower OR upper, edge-latch semantics; door emits nothing and
   does not conduct (pin negative); double doors independent (pin
   negative). If the immediate seam is not ready, a delay-1 door is a
   labelled deviation in the wave report, not parity.
6. **Items/recipe/UI (zc-items, zc-ui):** item row via
   `fuel_block(key, default_state, 200)`, stack 64; recipe
   spruce_planks ×6 → spruce_door ×3, `needs_table: true`;
   creative inventory default state only; schema drop on lower half
   only so per-cell loot can never double-pay.
7. **Deferred, recorded not faked:** villager/zombie door AI,
   wind-charge toggle, door sounds (no audio engine), taiga-village
   generation, fire spread (odds recorded), mob spawning in door
   cells, Anvil import `minecraft:spruce_door` + properties ↔
   descriptor state.

## 4. Test matrix (minimum before `--` is even discussed)

Shared with `oak_door.md` §4; spruce-specific pins:

1. Data: 3.0/3.0, map **34** (assert ≠ oak 13), fuel **200**
   (assert ≠ planks 300), recipe species-exact (oak planks and mixed
   planks craft nothing), `filterLight 0` despite opaque tiles.
2. Double door: spruce placed beside oak (both orders, both sides)
   pairs with handles meeting; powering one does not open the other.
3. Geometry/visual: opaque-layer rendering in both Faithful packs,
   handle side correct for hinge left/right, open and closed.
4. Partner-state symmetry guard: every spruce state has a partner
   differing only in `half`; props-arm shadowing guard (§2).

## 5. Owner questions

1. Land oak alone (64 states) to prove two-cell + use + redstone, or
   all 12 wooden doors together (768 states) once machinery exists?
   Spruce is a pure data row either way; iron/copper change rules and
   suit a second wave. (Same question as `oak_door.md` §5 — one
   decision covers both.)
2. State-key encoding vs save v2 timing — shared with beds and note
   block; decide before any door allocates.
3. Immediate neighbour-update seam now, or door first with a labelled
   delay-1 deviation?
4. `--` criteria: recommended only after placement + toggle +
   redstone + removal matrix pass and Marwan's visual verdict on
   panel/handle orientation in both Faithful packs. Registration
   alone (his 2026-12-26 «لا كمل بعدين» sequencing) does not earn it.
