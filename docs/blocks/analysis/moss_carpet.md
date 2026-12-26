# moss_carpet — deep analysis

## Headline

Absent entirely (no state, item, tile arm, or recipe in any crate), but it is
the cheapest honest landing in the remaining list: **1 state / 1 item / 0 new
tiles**, reusing the wool-carpet geometry and the already-bundled `moss_block`
Faithful tile. The trap is that it is **not a wool carpet clone** — the generic
`_carpet` props arm would paint it flammable wool with a black-wool map colour,
and `carpet_def` gives it no hoe tool. Its identity deltas (non-flammable,
piston-destroyed, no vibration occlusion, hoe-fastest, grass sound, map 27)
are all data, but they must be pinned explicitly before the key is added, or
the suffix arm silently wins. Its sibling `pale_moss_carpet` is a different
beast entirely (162 states, wall-climbing sides) and must not share this row.

## Minecraft spec (dump-verified)

Identical shape in 26.1 (block 1112, state 27813) and 1.21.11 (block 1110,
state 27611):

| Property | Value |
|---|---|
| States | **1** (no properties; not waterloggable in Java) |
| Hardness / blast | 0.1 / 0.1 |
| Tool | hoe fastest (`mineable/hoe`), **no harvest gate** — any tool or hand drops it |
| Drop | itself, always |
| Stack | 64 |
| Emission / filterLight | 0 / 0 (light passes; unlike `moss_block` filterLight 15) |
| Map colour | 27 COLOR_GREEN (same as `moss_block`) |
| Sound | grass [verify group] — not wool |
| Flammable / lava ignition | **No / No** (wool carpets are 60/20; pale moss carpet *is* flammable) |
| Push reaction | **Destroy** — breaks when pushed, sticky piston cannot pull it (wool carpet is Normal/pushable) |
| Shape | full footprint × 1/16 tall, no collision |
| Spawn surface | false (thin layer; spawn-proofing is a real use) |
| Vibration occlusion | **does not occlude** sculk vibrations (wool carpet does) |
| Llama equip | no (wool carpet yes) — consumer absent anyway |
| Fuel | none [verify] (wool carpet 67 ticks) |
| Compost | 30% chance to raise level |
| Instrument | harp [verify] |

Sources and consumers:

- **Crafting:** 2 moss blocks side by side → **3 moss carpets**; fits the
  2×2 inventory grid, no table needed. Feedstock (`zc:moss_block` item)
  already in tree.
- **Bone meal:** using bone meal on a moss block has a 25% chance to grow
  moss carpets (plus azalea/grass spread) on nearby surfaces — the renewable
  farm loop. Bone meal item exists but is inert; no use-on-block seam.
- **Generation:** lush caves, mangrove swamps (on roots; propagule-grown
  trees can generate it), trial-chamber entrance rooms. No lush-cave/mangrove
  biome or trial chambers exist here.
- **Support:** needs a solid block beneath; pops (with drop) when support is
  removed. Can sit on slabs/stairs/full blocks [verify sturdy-top predicate
  exactness].

Texture: there is **no `moss_carpet.png`** in either Faithful clone (f32/f64
checked) — the model reuses `moss_block.png`, already bundled. Allocation is
therefore 0 new tiles; do not spend an atlas slot inventing one.

## Current ZaCraftntion state

- Wool carpets landed wave 34: states 776–791 via `carpet_def`
  (`builtin.rs:1959`) — 1/16 `NonFull`, opacity 0, `has_collision: false`,
  tool `None`. Geometry is correct and reusable: `CARPET_EXTENTS` in
  `zc-meshing/src/mesher.rs:77` and the matching box in
  `zc-physics/src/shapes.rs:31`, both keyed on the **hard-coded id range
  776..=791**.
- The props arm `_ if key.ends_with("_carpet")` (`builtin.rs:3825`) sets
  blast 0.1, wool map colour by prefix (unknown prefix → black wool), wool
  sound, ignite 60 / burn 20, spawn_surface false. A naive
  `zc:moss_carpet` key inherits **all of it wrong**: flammable, wool sound,
  black map colour.
- `carpet_def` hard-codes `tool: ToolTag::None`; moss carpet needs Hoe.
  (Speed-only, no gate — `requires_correct_tool` stays false.)
- `zc:moss_block` exists (state 817, item, tile, map 27, grass sound,
  hoe) — the correct row to copy deltas from, not the carpet arm.
- Support-pop for carpets is absent project-wide (wave-34 deferral): wool
  carpets float when their floor is removed, and placement has no
  sturdy-top gate. Moss carpet inherits that gap; it is not moss-specific.
- Push reaction: `PushReaction::Destroy` exists and pistons already treat it
  as poppable (`zc-behavior/src/piston.rs:98`), so the piston delta is pure
  data once the arm sets it.
- No composter, no sculk vibration bus, no llamas, no bone-meal use seam —
  those consumers are absent for every block, recorded not faked.

## Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | Suffix-arm clone trap: `_carpet` arm paints flammable wool/black map | **Blocker for naive landing** | Explicit `zc:moss_carpet` arm must precede the suffix arm, with pin tests (map 27, 0/0 flammability, grass sound, Destroy) |
| 2 | Hard-coded extents ranges 776..=791 in meshing + physics | XS | Appended state falls to centred 8/16 fallback in both tables — the lever/candle fake. Extend both ranges or key on a descriptor; duplicated tables must stay in lockstep |
| 3 | `carpet_def` tool None vs hoe-fastest | XS | Parameterise tool or a `moss_carpet_def`; no harvest gate |
| 4 | No support gate / pop-with-drop | Shared | Same deferral as wool carpet; sturdy-top predicate is the shared seam (plates, snow, rails all queue on it) |
| 5 | Recipe 2 moss → 3 carpet absent | XS | Feedstock in tree; inventory-legal (no table). Count-only `Recipe` can express it today |
| 6 | Bone-meal spread producer absent | Shared | Use-on-block seam + moss-block spread feature; identity farm loop, deferred with bone meal generally |
| 7 | Compost 30% / vibration non-occlusion / generation | Deferred consumers | No composter, sculk bus, lush caves, or mangrove biome; record values now so the descriptor carries them |

## Plan (dependency-ordered)

1. **Row + arm + pins (XS, landable now):** append 1 state, item row, tile
   arm → existing `moss_block` tile; explicit props arm *before* the
   `_carpet` suffix arm (blast 0.1, map 27, grass sound, ignite/burn 0/0,
   spawn_surface false, push Destroy); hoe tool, no gate; extend both
   extents ranges. Pin tests: map/flammability/push/tool, and a guard that
   the suffix arm does not capture the key.
2. **Recipe:** 2 `zc:moss_block` → 3 moss carpet, inventory-legal.
3. **Support seam (shared):** sturdy-top placement gate + pop-with-drop,
   landing for all 17 carpets at once — do not special-case moss.
4. **Consumers as their systems land:** bone-meal moss spread (25% carpet
   growth), composter 30%, sculk non-occlusion flag, lush-cave/mangrove
   generation.

`--` recommendation: this is one of the few blocks that could honestly earn
`--` early — after steps 1–3 plus recipe, the only missing pieces are
shared-system consumers (bone meal/compost/generation) that no block has.
Whether that meets the `--` bar is the owner's standing criteria question;
do not award it unilaterally. Explicitly **not** part of this landing:
`pale_moss_carpet` (162 states: bottom × 4 sides none/low/tall, flammable,
wall-climbing geometry, 3 dedicated Faithful tiles) — separate analysis and
a connection-geometry customer.

## Owner questions

- Land moss carpet now as a one-state XS wave (registration-first), or batch
  it with the support-pop seam so all carpets get fixed together?
- Does `--` require the bone-meal farm loop, or is row+geometry+recipe+
  support enough given bone meal is absent project-wide?
- Extents ranges: extend the hard-coded 776..=791 ranges, or is this the
  moment to key carpet extents on a descriptor field before more thin
  blocks (snow layers, plates) append?
