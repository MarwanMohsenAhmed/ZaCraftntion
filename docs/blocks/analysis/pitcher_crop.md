# pitcher_crop — deep analysis and exact-parity plan

Block: `minecraft:pitcher_crop` (Java 1.20 "Trails & Tales"),
the growing form of a pitcher pod on farmland.
ZaCraftntion: **absent entirely** — no states, no
`pitcher_pod` item, no tiles, no behaviour
(`grep -rn pitcher crates/` is empty; only the unmarked
`pitcher_crop` / `pitcher_plant` lines in
`docs/blocks/BLOCK-LIST.md`). Counts only, no ids claimed:
**10 states / 1 item / 7 tiles** for the crop itself
(`pitcher_plant`, the harvest product and placeable tall
flower, is a separate BLOCK-LIST entry with its own
2 states; the sniffer is a mob, not counted here).
Faithful tiles verified present in both local clones
(f32 32×32, f64 64×64, single-frame, no `.mcmeta`
animation): `pitcher_crop_bottom`,
`pitcher_crop_bottom_stage_1..4`,
`pitcher_crop_top_stage_3`, `pitcher_crop_top_stage_4`
— plus `pitcher_crop_side` / `pitcher_crop_top`, which
belong to the mature `pitcher_plant` model, not the crop.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local
dumps (read directly, incl. `blockCollisionShapes.json`),
Minecraft Wiki `Pitcher Pod` / `Pitcher Plant` / `Bone
Meal`. Conflict order: official > structured dump > Wiki.
The dump encodes no growth formula, map colour, or
flammability, so those are Wiki-sourced; constants not
verified against a decompiled pull are flagged `[verify]`.

## 0. Verdict in one paragraph

Pitcher crop is the only **two-block-tall crop** and the
first block that is simultaneously a crop (farmland,
growth-points formula, age loot) and a double plant
(`half` partner cell, atomic two-cell creation/removal).
That combination is exactly what the current seams cannot
express: every crop hook is hard-coded to `wheat_age()`
(placement gate, support pop, farmland crop-above check,
random-tick dispatch, meshing tiles), `try_place` writes
exactly one cell, and neighbour updates are schedule-only,
so the upper half would be left floating for a tick (or
forever) when the lower breaks. It is also **not a cross
plant**: the model is a small custom 3D plant
(bottom/top stage textures, not diagonal quads) and —
unlike wheat/carrots — the lower half has a real, small
**collision box** (dump-verified below), so cloning the
wheat `sapling_def` cross row would be wrong in shape,
collision, and texture mapping at once. The identity
chain is ancient-plant economics: pod (sniffer-only
source) → 5 ages on farmland → harvest converts 1 pod
into 1 pitcher plant (→ 2 cyan dye), never multiplying —
bone meal advances the crop one stage at a time but
cannot duplicate the placed plant, and bees cannot
fertilize the crop in Java despite its `bee_growables`
tag. Land it only with the crop-descriptor generalisation
(carrots analysis) **plus** a two-cell partner seam shared
with doors/beds/tall flowers; an inert 10-state row would
fake parity while growing into a floating half.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 / 1.21.11 identical shape): block id
663/661, **10 states** = `age=0..4` × `half=upper|lower`,
default `age=0, half=lower`, hardness **0.0**, resistance
**0.0**, filterLight **0**, emitLight 0, transparent,
stack 64 (pod item), `drops: [1287]` (the pitcher pod
item id — a possible drop, not a self-drop; the crop
block has no item form). Wiki: map colour **7 PLANT**,
note-block instrument default (harp), sound type `crop`
(break/place/hit distinct from generic grass — do not
clone the small-flower Grass arm blind), **not flammable**
and does not catch fire from lava (clone trap vs wheat /
small flowers at 60), push reaction Destroy (pushed by a
piston it breaks with loot; sticky pistons cannot pull
it), not replaceable, tags `#crops` + `#bee_growables`
(the second tag is a trap in Java — see §1.4).

Only **7 of the 10 states are reachable**: lower at ages
0–4, upper only at ages 3–4 (the crop becomes two blocks
tall on reaching age 3). Upper ages 0–2 exist in the
state table but are never produced by growth or planting;
whether to allocate all 10 (dump parity, Anvil/save
translation safety) or 7 compact states is an owner
question (§6) — append-only allocation makes this a
one-way decision.

**Collision (dump `blockCollisionShapes.json`, state
order age×half):** upper halves have **no** collision;
lower age 0 collides as
`[0.3125, -0.0625, 0.3125]–[0.6875, 0.1875, 0.6875]`
(6/16 wide, 3/16 tall, sunk 1/16 into the farmland);
lower ages 1–4 collide as
`[0.1875, -0.0625, 0.1875]–[0.8125, 0.3125, 0.8125]`
(10/16 wide, 5/16 tall). This is the headline clone trap
vs every other crop (empty bounding box): you can stand
on / be pushed by a pitcher crop's base. Outline
(selection) shapes are larger and age-dependent
`[verify Mojang model]`; the visual model is a custom
multi-box plant per stage (lower texture
`pitcher_crop_bottom[_stage_N]`, upper texture
`pitcher_crop_top_stage_3/4` at ages 3/4), **not** a
cross — diagonal quads with a stretched stage texture
would be the lever/candle fake class.

### 1.2 Placement and support

A pitcher pod plants on **farmland only** (any moisture),
consuming one pod, creating lower age 0; the cell above
may be anything at planting (headroom is only needed
later, §1.3). Java light gates as other crops: planting /
survival needs raw brightness ≥ 8 at the crop, growth
≥ 9 `[verify exact split against decompiled
PitcherCropBlock — Wiki crop pages differ in phrasing]`.
Support rules are two-level:

- Lower half survives only on farmland; if the farmland
  breaks, is trampled to dirt, or reverts, the whole crop
  (both halves) breaks paying its loot table once.
- Upper half (ages 3–4) survives only on a lower half of
  the **same age** directly below; breaking either half
  destroys both and pays the loot table **once** — never
  one drop per half.
- Fluid wash-away and piston push destroy it with loot;
  lava destroys it with no drop `[verify]`.

**Trampling asymmetry:** age 0 can be trampled (entity
landing on the farmland destroys crop + farmland→dirt);
age ≥ 1 cannot be trampled — the opposite of assuming
uniform crop trampling, and it interacts with the
collision box (entities land *on* the base). Farmer
villagers plant pods (`#villager_plantable_seeds`) but
cannot harvest the mature crop.

### 1.3 Growth — exact formula

Same growth-points machine as wheat (full derivation in
`wheat.md` §1.3): on random tick of the **lower** half
only, if age < 4 and raw brightness ≥ 9 (sky ignoring
time of day — moonlit crops keep growing),

```
f = 1.0 + Σ over 3×3 below (3.0 hydrated farmland /
    1.0 dry farmland / 0 else; neighbours quartered)
if same crop on both axes or any diagonal: f /= 2
grow one age with probability 1 / (floor(25 / f) + 1)
```

"Same crop" means pitcher crop specifically for the
row-penalty. Four advances to maturity (vs wheat's
seven): hydrated alternating rows f=10 → 1/3 per random
tick, mean ≈13.7 min; hydrated solid f=5 → 1/6, ≈27.3
min; dry solid f=2 → 1/13, ≈59 min (same per-tick rates
as wheat, 4/7 the stages). Two pitcher-specific gates:

- **Headroom:** the age 2→3 advance creates the upper
  half, so it requires the cell above to be air (or
  replaceable `[verify]`); blocked headroom stalls growth
  at age 2 rather than destroying the crop. The 3→4
  advance rewrites both halves' age in place. Directly
  below the build-height limit the crop cannot grow past
  age 2 at all `[verify]`.
- **Bone meal advances exactly 1 stage** per use (works
  at every age 0–3, subject to the same headroom gate for
  2→3) — not the 2–5 ages of wheat/carrots. Four bone
  meal to mature from planting. This is the second
  headline trap: a generic crop bone-meal arm cloned from
  wheat would mature it in 1–2 uses. (Some secondary
  sources claim bone meal does nothing; Wiki `Bone Meal`
  + history 23w12a "Bone meal can now be used on pitcher
  crops" say otherwise — pin +1.)

At age 4 the crop **stays `pitcher_crop`** — it does not
auto-convert to `pitcher_plant` in the ground. Harvest
(breaking) is the conversion. Bees ignore a mature crop
in the ground (they only pollinate player-placed pitcher
plants), so a field of age-4 crops is not a bee farm.

### 1.4 Loot and the pod item's consumers

Any tool or hand, instant break (0.05 s), either half:

- **Age 0–3:** exactly **1 pitcher pod** (planting stock
  back; no multiplication at any age).
- **Age 4:** exactly **1 pitcher plant** (the tall-flower
  item), no pod.
- Fortune, Silk Touch, and shears change nothing; there
  is no seed bonus roll — cloning wheat's binomial loot
  here invents an economy. Support-loss pop, wash-away,
  and piston destruction pay the same table once;
  explosion decay 1/power `[shared explosion deferral]`.

The pod item (stack 64): planted (above); breeds chickens
and cuts chick growth time 10%; tames parrots; composter
**30%** (seed tier, not the plant's 85%). Its only
survival source is a sniffer finishing a dig (50/50 with
torchflower seeds `[verify split]`) on dirt-family blocks
— dirt, grass block, podzol, coarse dirt, rooted dirt,
moss block, pale moss block, mud, muddy mangrove roots;
explicitly **not** mycelium. No generation, chest loot,
trade, or recipe produces pods; the crop never drops
extra pods, so stock grows only via more sniffers.
Downstream, the harvested pitcher plant crafts into
**2 cyan dye**, composts at **85%**, is bee-pollinated
when player-placed, and — unlike other tall flowers —
cannot be bone-meal duplicated; all of that belongs to
the `pitcher_plant` analysis, but the crop analysis must
pin the negative that none of it applies to the crop
itself (no dye from crop, no bee fertilization in Java
despite `#bee_growables`, no duplication).

## 2. Current ZaCraftntion behaviour

- **Pitcher crop / pod / plant:** absent in every layer —
  no registry states, no items, no tiles in either pack,
  no loot arm, no behaviour. Both BLOCK-LIST lines
  unmarked. `zc:cyan_dye` also absent (only yellow/red
  dye materials exist), so even the harvest product would
  have no recipe.
- **The wheat template it would clone** (all hard-coded
  to `builtin::wheat_age`, states 658–665):
  - `builtin.rs`: `sapling_def` cross/cutout/opacity 0/
    **no collision**/hardness 0 — wrong shape class for
    pitcher (custom model + lower collision box, §1.1);
    props arm blast 0, map 18 (pitcher is 7), Grass sound
    (pitcher is `crop`), `random_tick`, push Destroy,
    flammability 0/0 (correct for pitcher by accident,
    wrong for wheat).
  - `zc-sim/interaction.rs`: `try_place` writes **one**
    cell, farmland gate keyed on `wheat_age(place_id)`;
    no two-cell placement, no partner validation, no
    planting light gate.
  - `zc-behavior`: support pop in `step_ground_plant`
    (farmland-only, **lootless** pop, single cell — an
    upper half would never be cleaned up); farmland
    dry-revert checks `wheat_age(above)` specifically, so
    a pitcher crop above dry farmland would not stop the
    revert (clone-trap bug, same as carrots); neighbour
    updates are schedule-only (delay-1), so partner
    cleanup would be observably late even if written.
  - `random_tick_wheat`: flat **1/4** advance roll and a
    light gate that subtracts sky darkening (open-sky
    crops stop at night) — both already documented wrong
    in `wheat.md`; cloning propagates both, and neither
    headroom nor upper-half creation exists.
  - `zc-items`: loot arm parses age from the
    `zc:wheat/aN` key suffix; `resolve_loot` takes
    `&BlockDef` only, no age/half context. `zc:bone_meal`
    exists as an inert material (bone-block recipe only)
    — no bone-meal interaction system at all.
  - `zc-meshing/tiles.rs`: per-age tile match on
    `wheat_age`; cross quads and single inset `NonFull`
    boxes with stretched UVs are the only plant geometry;
    meshing/physics extents are duplicated tables that
    have drifted before (farmland, carpet).
- **Absent systems:** sniffer (sole pod source), bees /
  pollination, composter, chickens/parrots breeding,
  villager farming, trampling, hoe tilling (farmland
  itself is creative-only), use-on-block seam (bone meal,
  planting-as-use), two-cell placement/removal (beds,
  doors, tall flowers all wait on it), immediate
  neighbour-update seam. A landed crop today would be
  creative-fed, single-cell, cross-textured, and
  collisionless — four simultaneous parity lies.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block/item/tiles absent (10 states, 1 pod item, 7 tiles) | Identity | S (as descriptor row) |
| 2 | Two-cell partner seam absent: atomic create (2→3 growth), break-either-half-removes-both, single loot, same-age validation | **Identity / architecture** | M (shared doors/beds/tall flowers) |
| 3 | Every crop seam hard-coded `wheat_age` (placement, support, farmland-above, growth, meshing) | High (architecture) | S–M generalisation (carrots plan 1) |
| 4 | Custom model + lower collision box vs cross/no-collision template; duplicated meshing/physics extents | High, player-visible | M (multi-box model seam) |
| 5 | Growth flat 1/4 + night-stopped light gate would be cloned; no headroom gate | High | S (shared exact formula) |
| 6 | Bone meal +1 stage (not 2–5, not inert); no use-on-block seam | Medium | M (shared seam) |
| 7 | Support pop lootless + single-cell (shared, worse here: orphan upper half) | Medium | S (loot-roll intent + partner cleanup) |
| 8 | No survival source: sniffer dig loop absent; no generation/trade substitute may be faked | High (creative-only) | L (mob wave) |
| 9 | Harvest product chain absent: `pitcher_plant` block/item, cyan dye ×2 recipe | Medium | S–M (separate entry, same wave ideally) |
| 10 | Trample age-0-only, farmer plant-not-harvest, bee negatives (no fertilize JE, ignore mature crop), compost 30% pod / 85% plant | Deferred systems, traps pinned | — |
| 11 | 10-vs-7 state allocation, outline shapes, light-gate split, dig split unverified | Low | XS data audit + owner call |

## 4. Plan (dependency order)

1. **Crop descriptor generalisation first** (carrots
   analysis plan 1, do not clone `wheat_age`): table in
   `zc-registry` keyed by crop identity — age range,
   tile per (age, half), loot kind, bone-meal advance
   (wheat/carrots 2–5, pitcher/torchflower **1**),
   two-tall flag — replacing the five `wheat_age` call
   sites. Farmland dry-revert keys on *any* crop;
   growth row-penalty keys on *same* crop.
2. **Two-cell partner seam** (shared, land once): atomic
   two-edit application in behaviour/sim (create upper on
   2→3, remove partner on break/pop/piston), partner
   validation on neighbour change without delay-1
   orphans, single-loot guarantee. This is the same seam
   doors/beds/tall flowers need; pitcher crop is a good
   proving case because both cells share one block id.
3. **Land the row:** allocate per §6 decision (10 states
   recommended), props blast 0, map 7 PLANT, `crop` sound
   group (add variant if missing), flammability 0/0,
   `random_tick` on lower only, push Destroy, drop None
   (age loot in items engine), spawn_surface false,
   replaceable false. Copy the 7 stage tiles from both
   Faithful clones; model via multi-box seam with
   per-(age,half) boxes, collision exactly §1.1
   (lower 6/16→10/16 wide, upper none) shared between
   meshing and physics — one extents table, not two.
   Creative inventory exposes the pod item only, not 10
   crop states (hide-list, wheat precedent).
4. **Item + loot:** `zc:pitcher_pod` as
   `block_item(..., PITCHER_CROP age0 lower)` so planting
   rides the farmland gate; loot arm age < 4 → 1 pod,
   age 4 → 1 pitcher plant, either half, exactly once.
   Pin tests: break upper age 4 → both cells air + 1
   plant; break lower age 2 → 1 pod; pop on farmland
   removal → same table; Fortune/silk no-op.
5. **Exact growth, shared:** growth-points formula +
   raw-light gate (wheat plan 3–4) as the family
   function, plus pitcher headroom gate (2→3 refused
   with solid above, resumes when cleared) and bone-meal
   +1 via use-on-block seam when it lands. Pin tests:
   f=10 denom 3, solid hydrated f=5 denom 6, dry f=2
   denom 13, diagonal penalty same-crop only, sky 15 +
   darkening 11 still grows, bone meal age 3→4 and
   2→3 blocked by ceiling.
6. **Harvest chain in the same wave if possible:**
   `pitcher_plant` (2 states, tall-flower partner seam
   reuse, cyan dye ×2 recipe + `zc:cyan_dye` item) so
   age-4 loot is not a dead item; label creative-fed
   until the sniffer lands — do not fake a generation
   feature or trader trade as a pod source.
7. **Deferred, recorded not faked:** sniffer dig loop
   (dirt-family set, not mycelium; 50/50 pod/seeds
   `[verify]`), bees (crop not fertilized JE, mature
   crop ignored, placed plant pollinated), composter
   30%/85%, chicken/parrot pod uses, farmer planting,
   trampling (age 0 only), hoe tilling, explosion decay,
   note-block instrument field.

## 5. Architecture notes

- Pitcher crop is where three deferred seams intersect —
  crop descriptor, two-cell partner, multi-box model —
  and each is shared with a queued family (carrots/
  potatoes/beetroots; doors/beds/tall flowers; candle/
  lever/stairs). Landing it as a wheat clone would
  entrench all three hard-codings at once; landing it
  after the seams makes it a table row plus a headroom
  gate. Recommended order: descriptor → partner seam →
  model seam → pitcher + torchflower crops together
  (torchflower crop is the single-cell sibling: 2 ages,
  bone meal +1, converts to the already-landed flower).
- Loot needs (age, half) context: prefer passing
  `BlockStateId` (or descriptor + age) into
  `resolve_loot` over a third key-parse arm (wheat
  precedent, carrots §5) — pitcher is the case where
  key-parsing breaks first, since upper/lower share age
  but must pay once.
- The lower collision box means `Shape::Cross` cannot be
  reused even as an interim: physics would let entities
  fall through the base while the model shows a solid
  plant. If the model seam slips, hold the block rather
  than ship cross geometry (candle precedent).

## 6. Owner questions

1. Allocate all **10 states** (dump parity incl.
   unreachable upper ages 0–2, safer Anvil/save
   translation) or **7 reachable** (compact, but a
   foreign upper-age-1 state has no home)? Recommended:
   10.
2. Land pitcher + torchflower crops together after the
   descriptor/partner/model seams, or pitcher alone
   first as the partner-seam proving case?
3. `--` criteria: after row + partner + exact growth +
   loot pins, with sniffer/bees/composter as named
   deferrals — or held until pods are survival-obtainable
   end-to-end (sniffer → pod → crop → plant → dye)?
   Recommended: held, ancient-plant identity is the
   obtaining chain (torchflower precedent).
