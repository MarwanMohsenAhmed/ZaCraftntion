# Jack o'Lantern — deep analysis

Status: studied 2026-12-26. `jack_o_lantern` is absent from
ZaCraftntion: no states, no item, no recipe. Its siblings landed in
wave 26 as single-state cubes (`pumpkin`, `carved_pumpkin`), which
means the facing machinery this block needs does not exist yet for
the family. Analysis only: allocates no IDs, changes no code or
BLOCK-LIST, does not claim `--`. Landing needs **4 states, 1 item,
1 tile** (`jack_o_lantern.png` verified in both Faithful clones;
top/bottom reuse `pumpkin_top`, sides reuse `pumpkin_side`).

Target edition: **Java Edition**.

Sources: local PrismarineJS dumps (1.21.11 + 26.1 `blocks.json`,
identical row), Minecraft Wiki "Jack o'Lantern", current tree.

## Minecraft spec (dump-verified)

- Block 297 (26.1) / 296 (1.21.11); states 7023–7026 / 6822–6825:
  `facing` enum ×4 (north/south/west/east), default north.
- Hardness 1.0, blast resistance 1.0, `mineable/axe` (speed only,
  **no harvest gate** — hand breaks and drops), stack 64,
  self-drop, full-cube collision/targeting, filterLight 15.
- **Emission 15** — brightest tier with glowstone/sea lantern.
  Works underwater (unlike torch); no fuel, never extinguishes,
  no redstone interaction, not waterloggable.
- Recipe: carved pumpkin + torch, shapeless. (Torch exists;
  carved pumpkin exists; recipe row is landable today.)
- Map colour orange (15, same as pumpkin row in tree) `[verify]`;
  wood sound group `[verify gourd sound]`; not flammable
  `[verify]`; compost chance 65% (data only, no composter).
- Placement facing = opposite of player horizontal look (face
  looks at the player), same convention as carved pumpkin,
  furnace, dispenser. No vertical facing.
- Face texture only on the facing side; other three sides plain
  `pumpkin_side`, top/bottom `pumpkin_top`.

## Identity consumers / negatives (pin these)

- **Not wearable** — only carved pumpkin goes on the head slot
  (enderman-stare protection). Jack o'lantern in helmet slot is a
  clone trap.
- **Not a golem head** — snow/iron golem construction requires
  carved pumpkin (or plain pumpkin pre-1.13 semantics; current
  Java: carved only `[verify]`). Jack must not substitute.
- No villager trade / structure generation of note; obtainable
  only by crafting (and creative). No natural generation.
- Snow/ice melt radius from emission 15 is a lighting-consumer
  behaviour (shared with glowstone/torch), not block logic.
- Piglin/enderman interactions: none beyond carved's.

## Current ZaCraftntion state

- `pumpkin`/`carved_pumpkin`: single states, opaque cubes 1.0,
  axe tool tag, map 15, wood sound, tiles top/side/carved-face.
  **Carved face is on all four sides** (no facing states), so the
  family already deviates visibly; jack landing alone with facing
  would make carved the odd one out.
- Emission-15 cube precedent exists (glowstone state 20,
  sea-lantern class rows); lighting engine handles it.
- `facing_from_look` exists in `zc-sim` interaction (command
  block/piston arms) but no horizontal-only opposite-look arm for
  gourd/furnace-class blocks yet.
- No shears, so carved pumpkin itself is creative-only in
  Survival (shears-on-pumpkin carving + 4 seeds absent); jack
  recipe therefore Survival-unreachable until shears land.
  Pumpkin farming (stem growth) also absent.

## Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | facing ×4 | absent (siblings 1 state) | M |
| Emission | 15, underwater-safe | precedent ready | — |
| Recipe | carved + torch shapeless | both ingredients exist, row absent | S |
| Placement facing | opposite horizontal look | no gourd arm in `try_place` | M |
| Face texture | facing side only | carved shows face ×4 sides | M |
| Survival source | shears carve pumpkin | no shears/stem farming | M (shared) |
| Wearable/golem negatives | carved only | no helmet/golem systems yet | record |
| Compost/melt | 65%, melt radius | no composter/melt | deferred |

## Plan (dependency-ordered)

1. Family facing wave: append 3 extra carved states + 4 jack
   states (existing carved state stays default north), descriptor
   or helper `gourd_facing(id)`, tile arm picks face tile only on
   facing direction. Owner: `zc-registry` + `zc-meshing`.
2. `try_place` arm: horizontal opposite-look facing for both
   gourds (reuse `facing_from_look`, clamp to horizontal).
   Owner: `zc-sim`.
3. Item row (stack 64) + shapeless recipe carved+torch.
   Owner: `zc-items`.
4. Pin tests: emission 15, hand-harvest drop, face-only-on-facing
   tile selection, placement facing for 4 look directions,
   recipe resolution. Negative pins recorded for wearable/golem
   when those systems land.
5. Shears carving + pumpkin stem farming are separate waves;
   until then Survival-unobtainable is a documented deferral,
   not a blocker for the row.

## Owner questions

1. Land jack together with carved-facing fix (recommended —
   one family wave) or jack alone?
2. `--` after facing+recipe+emission, or hold for shears
   Survival source?
