# copper_torch — deep analysis and exact-parity plan

Status: studied 2026-12-26. `copper_torch` is absent from ZaCraftntion
entirely (no state, item, tile, or recipe; `grep copper_torch crates/`
is empty). Analysis only: allocates no IDs, changes no code or
BLOCK-LIST, claims no `--`. Landing the family needs **5 states,
1 item, 1 tile** (standing + 4 wall facings, one shared Faithful
texture), plus a copper nugget item for the recipe — and only as part
of the torch-family machinery pinned in `torch.md` / `wall_torch.md`.

Target edition: **Java Edition** (added 1.21.9, "The Copper Age").
Bedrock underwater/coloured torches out of scope.

Sources: local PrismarineJS minecraft-data dumps (Java 26.1 and
1.21.11 `blocks.json`/`items.json`), Minecraft Wiki "Copper Torch",
current ZaCraftntion code cited inline. Companions: `torch.md`,
`wall_torch.md`, `soul_torch.md`, `copper_bulb.md`.

## 0. Verdict in one paragraph

Copper torch is the ordinary torch with a green flame and exactly
three deltas: a recipe with a third ingredient (copper nugget on top
of coal/charcoal + stick, so a crafting table is required), a
consumer recipe (copper lantern), and two defining **negatives**
against its copper family — it does **not oxidize** (no
exposed/weathered/oxidized/waxed variants exist; the copper is part
of the fuel) and it is **not** a metal block (0/0, wood sound, no
tool gate). Emission is **14**, identical to ordinary torch, so it
melts snow/ice on the same radii — the opposite trap from soul torch
(10, never melts). The live landmine in our tree: the props arm
`_ if key.contains("copper")` (`builtin.rs:4121`) sits **before** the
`zc:torch` arm and would paint a naively-added `zc:copper_torch` with
blast 6.0, map colour 15, metal sound, and a stone-tier pickaxe
harvest gate — every one wrong. Landing it before the torch-family
machinery (wall form, sturdy-face placement, support pop, fluid
wash) ships a floating, waterproof, ceiling-mountable green torch;
landing it via the copper cube template ships a pickaxe-gated metal
stick. Both are fake parity.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Java value |
|---|---|
| Standing block | `minecraft:copper_torch`, **1 state**, no properties |
| Wall block | `minecraft:copper_wall_torch`, **4 states**, `facing=north/south/west/east` |
| Item | `minecraft:copper_torch` only; wall form drops the copper torch item |
| Stack | 64 |
| Hardness / blast resistance | 0 / 0 |
| Breaking | instant, hand or any tool, always drops one copper torch, no durability cost |
| Light emission | **14** both forms (= ordinary torch; soul 10, redstone 7) |
| Light filtering | transparent, `filterLight 0` |
| Collision | none (`boundingBox: empty`) |
| Outline/model | same 2×10×2 px element as torch; wall form tilted −22.5° (`wall_torch.md` §1.4) |
| Sound type | wood **[verify against Mojang data — dump has no sound field; family-consistent]** |
| Map colour | 0 NONE **[verify — same caveat]** |
| Flammable / catches from lava | No / No |
| Note-block instrument | default harp |
| Block tags | `wall_post_override` (standing form) **[verify]**; **not** `piglin_repellents` (that is soul family only) |
| Oxidation | **none** — no stage/waxed variants in either dump; honeycomb/axe/lightning do nothing to it |
| Redstone | no signal, not a conductor |
| Waterloggable | No (Java); cannot be placed into water/lava |

Dump check: 26.1 lists `copper_torch` as block 292 / state 7011 and
`copper_wall_torch` as block 293 / states 7012–7015; 1.21.11 has the
same shape at block 291 / state 6810 and block 292 / states
6811–6814. Both agree: hardness 0, resistance 0, stack 64,
transparent, `emitLight 14`, `filterLight 0`, empty collision, drop =
copper torch item (26.1 item 367; `copper_nugget` item 1307). Only
numeric ids moved between versions. Note the wall form is its own
BLOCK-LIST entry (`copper_wall_torch`, line 312) — this analysis
covers the family contract; the parent marks entries.

`facing` semantics are the torch family's: direction the top leans,
away from the support; support cell is `pos - facing`. Reuse the
wall-torch convention and its sign pin; do not re-derive.

### 1.2 Obtaining

- Crafting: copper nugget + coal **or charcoal** + stick, shaped
  vertical column of three (nugget top, fuel middle, stick bottom),
  yields **4 copper torches**. Three-high does not fit the 2×2
  inventory grid — crafting table required (unlike ordinary torch,
  like soul torch).
- Copper nugget source: 1 copper ingot → 9 nuggets (shapeless), or
  smelting copper tools/armour. **Neither copper ingot nor copper
  nugget exists as an item in ZaCraftntion today** (`grep
  copper_ingot|copper_nugget crates/` empty), and there is no
  smelting, so the recipe is unlandable until the copper item chain
  (raw copper → ingot → nugget) lands. Gold nugget exists
  (`zc:gold_nugget`, 9⇄ingot recipes) as the template.
- Ingredient in: copper lantern (8 copper nuggets around a copper
  torch; emission 15, oxidizes through 4 stages × waxed — 8
  BLOCK-LIST entries, separate analyses). Pin the consumer here so
  the item is not a dead end; do not confuse the lantern's oxidation
  with the torch's non-oxidation.
- No natural generation as a placed block of consequence; supply is
  crafting. Renewable once copper smelting exists.

### 1.3 Light behaviour

- Emission 14 at the torch cell, −1 per taxicab step: level 1
  reaches 13 steps, spawn-safe radius identical to ordinary torch.
- **Melts snow layers within taxicab 2 and ice within taxicab 3**,
  same as ordinary torch (Wiki). This is the light-level consumer
  contract, not a copper special case; the pin is that copper and
  ordinary torches melt identically while soul torch never does.
  Cloning soul torch's row (10) would break this silently; cloning
  ordinary torch's row is correct here.
- Held/dropped items emit no dynamic light (vanilla).
- Particles: green flame + smoke at the head; cosmetic, client-side,
  no particle system exists yet (shared deferral). Flame colour is
  the block's whole visual identity — texture and particles carry
  it, light level does not.

### 1.4 Placement, support, fluids, pistons

Identical to the torch family contract (`torch.md` §1.3/§1.5,
`wall_torch.md` §1.2/§1.3), restated as pins:

- Top face of a sturdy support → standing; side face → wall form
  facing away from support; underside never places; invalid-surface
  snap fallback per the family placement search.
- Support loss (mined, exploded, piston-moved, converted) → pop and
  drop one copper torch item, on every edit path.
- Water flowing into the cell → washed away, drops item. Lava
  flowing in → destroyed, no drop. Cannot be placed into fluids.
- Piston push or push-into-cell → pop with drop; never pushed, does
  not count toward the 12-block limit (`PushReaction::Destroy`).
- Blast 0: destroyed by any explosion reaching it; drop follows
  generic explosion decay (shared explosion rework).
- Falling-block interactions as ordinary torch (rest/break/
  fall-through), torch survives.
- Honeycomb on a placed copper torch: nothing (no waxed variant).
  Axe on it: instant break like any tool, no scrape state. These
  negatives must be pinned against the future oxidation/use-on-block
  systems so a generic "copper" rule never swallows the torch.

## 2. Current ZaCraftntion implementation

### 2.1 What exists to reuse

- **Ordinary torch row** `zc:torch` state 18 (`builtin.rs:2083`):
  opacity 0, emission 14, cutout, `NonFull`, no collision, hardness
  0; props arm (`builtin.rs:4518`) wood sound,
  `PushReaction::Destroy`, `spawn_surface = false`, blast 0 / map 0
  by default. Copper torch is this row verbatim with a different
  key/drop — emission included.
- **Lighting engine** consumes emission generically with
  fixture-tested taxicab falloff; needs zero changes.
- **Recipe ingredients partially exist**: `zc:coal`, `zc:stick`
  items and the ordinary torch recipe (coal + stick → 4,
  `needs_table: false`, `zc-items`) are the template; copper torch
  differs by the nugget ingredient and `needs_table: true`. The
  `any_of` group mechanism can express coal-or-charcoal once
  charcoal exists.
- **Tiles**: Faithful `copper_torch.png` verified present in both
  f32 (32×32) and f64 (64×64) clones, single frame, not animated;
  not yet copied into either bundled pack. One new tile serves all
  five states (mirror the ordinary torch top/side/bottom split or
  single-tile UV windows if the model wave lands first — parent
  decides with wall-torch geometry).
- **Geometry/targeting**: standing extents 7/16..9/16 × 0..10/16
  exist in meshing + physics for `zc:torch`; reuse verbatim.

### 2.2 What is missing or wrong

1. **The block itself.** No standing state, no wall states, no
   item, no tile in packs, no recipe. Creative inventory, `/give`,
   and crafting all dead-end.
2. **The `contains("copper")` props trap (copper-specific, live).**
   `builtin.rs:4121` matches any key containing "copper" before the
   torch arm at 4518: blast 6.0, map 15, `SoundGroup::Metal`,
   stone-tier pickaxe gate with `requires_correct_tool`. A
   `zc:copper_torch` row added without an earlier explicit arm (or
   fixing the substring arm to an explicit member set, as the
   oxidation analyses already demand) inherits all four wrong
   values — hand-breaking would take the gated path and could drop
   nothing. Same trap awaits `copper_wall_torch` and any future
   copper non-cube (chain, lantern stages have their own rows).
   This is the single most likely silent defect in landing this
   block; pin it with a registry test, not a comment.
3. **Every torch-family defect would be inherited by clone.** No
   wall form, no sturdy-face placement gate, placement into fluids
   allowed, no support pop, fluids dammed instead of washing away,
   piston pop drops nothing (`torch.md` §2.2 items 1–6). Copper
   torch must land *with or after* the family machinery,
   parameterised by (emission, item key, tile), not as a
   copy-pasted third torch — and explicitly without redstone power
   semantics or soul repellent membership.
4. **Copper item chain absent.** No copper ingot, no copper nugget,
   no smelting (raw copper block/ore rows exist but dead-end).
   Recipe cannot land honestly until nugget exists; a creative-only
   row first is the recorded interim, not parity.
5. **Charcoal absent** (shared): coal-or-charcoal alternative
   unrepresentable until furnace/smelting.
6. **No copper lantern consumer** (8 variants, oxidation family);
   recorded, separate analyses.
7. **No particles, no melt consumers** (shared deferrals; melt
   positive pinned in §1.3 for the snow/ice waves).
8. **Creative-inventory flooding risk**: five states must surface
   as one copper torch entry, same semantic hiding as wall/soul
   torch variants.

## 3. Gap table

| Area | Java | ZaCraftntion today | Severity |
|---|---|---|---|
| Standing state | `copper_torch`, emission 14 | absent | H |
| Wall states | `copper_wall_torch` ×4 | absent (family-wide) | H |
| Props row | 0/0, wood, no gate, map 0 | `contains("copper")` arm would give 6.0/metal/stone-gate/map 15 | **H (trap)** |
| Item/recipe | 4 per craft, table required | absent; nugget/ingot items absent | M |
| Emission/falloff | 14, level 1 at 13 steps | engine ready, no emitter | — once row lands |
| Snow/ice melt | melts, dist 2 / 3 | no melt consumer; positive unpinned | defer, pin now |
| Oxidation | never; no waxed variant | no oxidation system; negative unpinned | defer, pin now |
| Placement support | sturdy top/side, snap | none (family-wide) | H (shared) |
| Support loss / wash / piston | pop + drop; lava no drop | float/dam/no-drop (family) | H (shared) |
| Tile | Faithful `copper_torch.png` f32+f64 | in clones, not in packs | XS |
| Copper lantern consumer | 8 nuggets + copper torch | absent (8 variants) | defer |
| Particles | green flame + smoke | no particle system | defer |

## 4. Exact-parity plan (dependency order)

1. **Torch-family machinery first** (`torch.md` §4 steps 1–7):
   sturdy-face query, wall-state allocation pattern, placement
   selection, support pop, fluid wash policy, piston drops, tilted
   wall geometry. Parameterise by descriptor (standing key, wall
   key prefix, emission, item key, tile set) so ordinary, soul,
   copper, and redstone torches are rows, not clones.
2. **Fix the substring arm before adding the key**
   (`zc-registry`): replace `key.contains("copper")` with an
   explicit member set of the landed copper cubes (oxidation
   descriptor work), or at minimum place an explicit
   `zc:copper_torch | zc:copper_wall_torch/…` arm before it.
   Explicit set is the architecture answer — ore/raw/torch/chain/
   lantern must never be painted by substring. Guard test: every
   key containing "copper" resolves to its intended props row.
3. **Registry rows** (append-only, parent allocates ids): standing
   `zc:copper_torch` + four `zc:copper_wall_torch/facing_*`,
   emission 14, opacity 0, cutout, `NonFull`, no collision,
   hardness 0; props wood, Destroy, no spawn surface, blast 0,
   map 0, no tool gate; drop forced to `zc:copper_torch` on all
   five states. Family predicate helpers extended, not duplicated.
4. **Copper item chain + recipe** (`zc-items`): `zc:copper_ingot`
   and `zc:copper_nugget` material items (gold-nugget template:
   ingot → 9 nuggets, 9 nuggets → ingot), smelting raw copper →
   ingot when furnace lands; recipe nugget + coal + stick → 4,
   `needs_table: true`; charcoal joins the fuel any-of when it
   lands. Until the nugget exists, row is creative-only and must
   be labelled as such.
5. **Tile** (`zc-meshing` + packs): copy Faithful
   `copper_torch.png` into both packs; map per face mirroring the
   ordinary torch split, or single-tile UV windows if the model
   wave has landed. Atlas cost 1–3 tiles; parent allocates.
6. **UI**: one creative entry (standing form), wall variants hidden
   semantically via the family predicate.
7. **Deferred consumers, recorded not faked:** copper lantern
   family + recipe, green-flame particles, snow/ice melt positive
   test with those blocks, charcoal recipe alternative, oxidation
   negatives (honeycomb/axe/lightning no-ops) pinned when those
   systems land.

## 5. Test pins

- Registry: five states emission **14** (not soul's 10), opacity 0,
  no collision, hardness 0, **blast 0** (not copper-cube 6.0),
  map 0 (not 15), wood sound (not metal), **no tool gate** —
  hand-break drops the item (the `contains("copper")` clone pin);
  drop `zc:copper_torch` from every state including wall forms.
- Light: falloff `max(0, 14 - Manhattan)`; level 1 at exactly 13
  steps; identical profile to ordinary torch, distinct from soul.
- Placement matrix inherited from torch family with copper item:
  top → standing, each side → wall facing away from support
  (sign pin), underside refused/snapped, into water/lava refused,
  item consumed only on success.
- Support/fluids/piston: support mined → pop + copper torch drop;
  water wash → drop; lava → no drop; piston push → drop, not
  counted toward 12.
- Recipe: nugget + coal and (when landed) charcoal each yield 4;
  requires table (2×2 inventory craft refused); ingot ⇄ 9 nuggets;
  ordinary/soul torch recipes unchanged.
- Oxidation negatives (with that system): placed copper torch
  never changes stage over time, honeycomb does not wax it, axe
  does not scrape it, lightning does not alter it; no
  exposed/weathered/oxidized/waxed copper torch keys exist.
- Melt positive (with snow/ice waves): snow layer within 2 and
  ice within 3 of a copper torch melt exactly as with ordinary
  torch; soul torch control does not melt.
- Creative inventory shows exactly one copper torch entry.

## 6. Owner questions and uncertainties

1. **Land with the torch-family wave or after?** Recommend: copper
   torch rides the same wave as wall/soul torch as the descriptor's
   third row — cheapest proof the parameterisation is real, and
   the `contains("copper")` fix then lands once for all copper
   non-cubes. Standalone first is fake parity with a metal props
   row.
2. **Creative-only interim?** If the family wave lands before the
   copper ingot/nugget chain, the block is uncraftable in survival.
   Recommend landing rows + recipe together once nugget exists, or
   explicitly labelling the interim creative-only in the wave
   report — owner's call, recorded either way.
3. **`--` criteria:** recommend holding until family
   placement/pop/wash + recipe (incl. nugget chain) + props-trap
   pin land; copper lantern, particles, and melt consumers as
   named deferrals. Non-oxidation is `--`-relevant only as the
   pinned negative once oxidation exists.
4. Uncertainties flagged, not asserted: wood sound group and map
   colour 0 (dump carries neither; family-consistent, verify from
   Mojang data), `wall_post_override` membership, exact
   shaped-recipe column orientation. All are data pulls at
   implementation time, none should be guessed.
