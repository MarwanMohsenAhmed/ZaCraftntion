# iron_door — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behavior in
`crates/`; only the BLOCK-LIST entry). Java Edition is the target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`, read directly;
identical shape in both), Minecraft Wiki "Iron Door" / "Door" (read
2026-12-26), the sibling `oak_door.md` analysis for shared door
machinery, and the current ZaCraftntion code cited inline. No
state/tile/item ids are claimed — allocation is the parent's serialised
job; this file states counts only (**64 states**, **1 item**, **2
tiles**).

## 0. Verdict in one paragraph

The iron door is the door family with three rule inversions, and each
one is a descriptor flag, not a special case: it is **not hand-openable**
(redstone only — the entire point of the block), it is **pickaxe-mined
with no harvest gate** in current Java, and it is **non-flammable, not
fuel, and zombie-proof**. Everything structural is shared with oak:
vertical two-cell atomic placement/removal, state-derived 3/16 panel
geometry shared by meshing/collision/raycast, hinge solver, immediate
neighbour-update redstone with edge-latched `powered`. Landing iron
before that machinery exists would fake the one property players build
with it for — a door that stays shut until powered. Recommended:
land as a descriptor row in the same wave that proves doors (oak
first), with `hand_openable: false` pinned by a test that right-click
places against it instead of toggling.

## 1. Minecraft spec

### 1.1 Identity and states

Dump-verified both versions (26.1 block 260, states 6797–6860; 1.21.11
block 259): same five properties as every door — `facing` ×4
(north/south/west/east), `half` ×2 (upper/lower), `hinge` ×2
(left/right), `open` ×2, `powered` ×2 = **64 states**. Halves agree on
everything except `half`. Default: facing=north, half=lower,
hinge=left, open=false, powered=false. No `waterlogged` in Java;
displaces water, air pocket underwater. No block entity.

### 1.2 Static properties (iron deltas vs oak)

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 5.0 / 5.0 (oak 3.0/3.0) | dump |
| Tool | pickaxe-effective (`mineable/pickaxe`); **no harvest gate** — since 1.21.4 it drops when broken with any tool or by hand | dump + Wiki history |
| Transparent / light | transparent, `filterLight` 0, emission 0 | dump |
| Shape | 3/16 panel, full width/height per half (same as oak) | Wiki |
| Map colour | 6 METAL | Wiki |
| Sound | metal sound type; dedicated door open/close events audible to 16 blocks | Wiki |
| Flammable / fuel | **not flammable, not fuel**; immune to fire and lava | Wiki |
| Piston | push reaction Destroy (pushed ⇒ breaks and drops; pulled ⇒ nothing) | Wiki |
| Item | stack 64 | dump |
| Spawn surface | false; mobs can spawn in the cell (non-full) | Wiki |
| Comparator / instrument | no comparator signal; note-block instrument [verify — metal material suggests iron xylophone] | — |

Mining arithmetic with our formula `ceil(h×30/speed)`: hand 150 ticks
(7.5 s, drops), wooden pickaxe (2) 75, stone (4) 38, iron (6) 25,
diamond (8) 19, golden (12) 13 [verify ceil pins]. The pre-1.21.4
"pickaxe required or no drop" rule is dead — do not encode
`requires_correct_tool`; that is the clone trap for this block, and
copper doors (stone-pickaxe gate) differ again, so the gate must be a
per-row descriptor field, never family-derived.

### 1.3 Obtaining

- Crafting: **6 iron ingots** in a 2×3 shaped pattern → **3 iron
  doors**, table required. Our recipe model expresses counts +
  `needs_table: true`; shaped exactness deferred with the crafting
  grid, same recorded deviation as oak. `zc:iron_ingot` already exists
  in `zc-items`; survival source still waits on furnace smelting.
- Generation: strongholds (often). No structures yet; record only.
- Loot: breaking either half drops exactly one door, partner removed
  silently; creative drops nothing; lone upper half drops nothing,
  lone lower drops the door; support loss drops the door. Explosion
  one drop total [verify decay once, lower half].

### 1.4 Placement

Identical to oak §1.4: two cells atomically, both replaceable, sturdy
full top face below the lower half (farmland does not support),
`facing` from player look, hinge solver (double-door pairing — any
material pairs, so iron beside oak hinges outward — then solid-face
majority, then aim-point tiebreak via `RaycastHit.hit_point`), initial
`open`/`powered` from signal at placement [verify decompiled].
Nothing consumed on refusal.

### 1.5 Opening and redstone — the identity

- **By hand: nothing.** Right-clicking an iron door does not toggle
  it; the click falls through to placement against the panel (or
  whatever held-item use applies). Wind-charge blasts likewise cannot
  toggle it. Villagers/piglins cannot open it; zombies cannot break
  it on Hard. This is `hand_openable: false` in the descriptor —
  sim, mob AI, and wind charge all query the same flag.
- **By redstone:** immediate neighbour update, signal read at either
  half, edge-latched exactly as oak: rise ⇒ `powered=open=true`, fall
  ⇒ `powered=open=false`, both halves rewritten together. Because
  there is no hand toggle, `open == powered` always holds for iron
  after any update — a useful invariant test, and the reason a lever
  is effectively a lock here while it is not for oak.
- Panel teleports between AABBs, does not push entities; standing on
  the lower panel and jumping onto the top works as oak.

### 1.6 Support loss, fluids, fire

Support removed/moved/destroyed or either half removed by any path ⇒
whole door removed immediately, one drop (survival). Water/lava flow
around, never wash away; placement displaces fluid in both cells.
Fire cannot spread to it and lava does not destroy it — the fire
engine must read flammability 0/0 from the row, not a material guess.

## 2. ZaCraftntion today — gap table

| Area | Minecraft | ZaCraftntion now | Gap |
|---|---|---|---|
| States/item/tiles | 64 states, stack-64 item, `iron_door_top`/`_bottom` Faithful tiles (present f32+f64) | absent everywhere | descriptor row, §3.1 |
| Hand use | refused; click places against panel | no door; lever toggle hard-coded in `try_place` (`crates/zc-sim/src/interaction.rs:83`), no general use-on-block, no sneak read | use seam must consult `hand_openable` |
| Redstone | immediate, either half, edge-latched | `neighbor_changed` schedule-only (`crates/zc-behavior/src/lib.rs:677`); `is_redstone_reactive` has no door | immediate-update seam (shared oak/note/sponge) |
| Geometry | 3/16 panel from facing/hinge/open | duplicated `NonFull` extents tables in meshing + physics, centred 8/16 fallback | one shared panel function |
| Placement/removal | atomic two-cell + sturdy support + hinge solver; partner cleanup, one drop, every path | `try_place` one cell/one `BlockEdit`; no sturdy-face predicate | two-edit outcome + edit-application cleanup (shared bed/chest) |
| Mining | pickaxe-fast, hand drops, 150 ticks | tool tiers/speeds exist; no door row | data only; pin no-gate |
| Recipe | 6 iron ingots → 3, table | recipe model + `zc:iron_ingot` exist | data row only |
| Sound/fire/fuel | metal type, open/close events; 0/0 flammability; not fuel | `SoundGroup` has Metal/Iron variants; no audio engine; flammability fields exist | data rows; events recorded |

## 3. Implementation plan (dependency order)

1. **Descriptor row** in the door family table (oak analysis §3.1):
   `hand_openable: false`, tool pickaxe, harvest gate none, hardness/
   blast 5.0/5.0, map 6, metal sound, flammability 0/0, fuel 0, push
   Destroy, opacity 0, spawn_surface false, drop = item on lower half
   only. State-key encoding decided once with beds/note block before
   allocating 64 states.
2. **Shared machinery** (not iron-specific): panel extents function
   consumed by meshing+physics, two-cell placement with hinge solver,
   partner cleanup + exactly-one-drop at edit application, sturdy-face
   predicate, use-on-block seam with sneak bypass, immediate
   neighbour-update redstone arm. Iron adds no code paths beyond the
   descriptor row — if it does, the descriptor is wrong.
3. **Items/recipe/UI:** item row stack 64 (not `fuel_block`), recipe
   iron_ingot ×6 → iron_door ×3 `needs_table: true`, creative
   inventory default state only (hide 63 variants).
4. **Deferred, recorded:** stronghold generation, door sounds (no
   audio engine), zombie/villager/wind-charge consumers (flag ready),
   note-block instrument [verify], Anvil mapping
   `minecraft:iron_door` + properties ↔ descriptor state.

## 4. Test matrix (iron-specific, beyond oak §4)

1. Right-click both halves, empty hand and holding a block: never
   toggles; placement against panel succeeds; sneak same result.
2. Lever/button/wire powering lower and upper half: opens/closes
   immediately (same tick), `open == powered` invariant after every
   update, double iron doors independent, iron+oak pair independent.
3. Mining: hand 150 ticks drops one; wooden pickaxe 75; axe is
   wrong-tool speed but still drops (no gate pin).
4. Fire/lava adjacency: never ignites, never burns away; flammability
   data pin 0/0; not accepted as furnace fuel.
5. Removal paths (mine upper/lower, support loss, piston push/pull,
   explosion): exactly one drop, partner gone same tick.
6. Data pins: 5.0/5.0, map 6, recipe counts, partner-state symmetry.

## 5. Owner questions

1. Land iron in the first door wave as the `hand_openable: false`
   proof, or oak-only first and iron+copper second? (Recommended:
   same wave — one descriptor row, and it prevents the use seam being
   built hand-toggle-only.)
2. `--` criteria: recommended only after the §4 matrix passes plus
   Marwan's visual verdict on panel/handle orientation in both
   Faithful packs, same bar as oak.
