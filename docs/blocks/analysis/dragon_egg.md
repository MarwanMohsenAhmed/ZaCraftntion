# dragon_egg — deep analysis and exact-parity plan

Status: absent entirely (no state, item, tile, or behaviour; only
the BLOCK-LIST entry). Java target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Dragon egg" (accessed 2026-12-26), current code cited inline.

## 0. Verdict

Absent, and its identity is not the cube row — it is the
teleport-on-touch trophy. Static row is trivial and dump-verified
identical in both versions (26.1 block 394 / state 9478;
1.21.11 block 393 / state 9277): single state, hardness 3.0,
blast 9.0, emission **1**, filterLight 0, stack 64, self-drop.
But a naive landing as an inert gravity cube would fake parity:
in Minecraft you *cannot mine it* — attack/use makes it teleport
away, and the only survival collection routes are gravity tricks
(fall onto a non-full block) or a piston push, both dropping it
as an item. None of the seams that identity needs exist yet:
no use-on-block/attack-intercept hook, no End dimension or
ender dragon to source it, no particles. The gravity engine and
piston push-reaction schema, however, already exist, so the
collection loop is closer than the source loop.

## 1. Minecraft spec

| Property | Value |
|---|---|
| States | 1 (no properties; dump-verified both versions) |
| Hardness/blast | 3.0 / 9.0 |
| Tool | any tool or hand; no harvest gate (dump: diggable, no harvestTools restriction) |
| Drops | itself as item — but see teleport: direct mining normally impossible |
| Emission | **1**, constant |
| Light blocking | filterLight 0 (transparent class; does not block light despite looking solid) |
| Map colour | **29 COLOR_BLACK** |
| Sound | stone-type [verify dedicated group] |
| Gravity | yes — falls when unsupported; placed on a non-solid block it rests without falling; falling form does not suffocate or crush entities |
| Teleport | attack (Survival/Adventure) or use (also Creative use) triggers teleport instead of mining: destination is an air block within 31×15×31 centred on the egg (up to 15 horizontal, 7 vertical), centre-weighted; destination must have ground beneath, then gravity still applies; up to 1,000 attempts — if no valid air block exists, the egg becomes mineable normally |
| Particles | portal particles at old and new positions with a trail; no teleport sound (pinned quirk) |
| Piston | push reaction destroys-as-item: pushed by a piston it drops as an item instead of moving |
| Falling break | falls onto a block less than full height (torch, bottom slab, …) → drops as item (the classic torch trick) |
| Explosion | always drops as item (no decay loss) |
| Source | exactly one per Java world: generated at x=0, z=0 on top of the exit portal when the ender dragon is first defeated; respawning the dragon produces no second egg (Bedrock's second egg is a bug, excluded) |
| Rarity | epic item tier (purple name) |
| Model | custom tapered egg model (stacked inset boxes narrowing to the top), not a full cube; outline/collision extents [verify against Mojang model — do not guess] |
| Crafting | none; no recipe in either direction |

Negatives to pin: not flammable, not fuel, emits no redstone
power, not a beacon base, dragon itself can destroy it (no
dragon-immunity despite being its product), teleport has no
sound, second dragon kill gives no second egg.

## 2. Current ZaCraftntion

- No `zc:dragon_egg` anywhere in `crates/` (grep 2026-12-26);
  BLOCK-LIST line 413 unmarked.
- Gravity exists: `BlockProps.gravity` (sand/gravel/powder arms
  in `builtin.rs`) with falling-block entities, landing, and
  neighbour wake — the egg's fall half is schema-only.
- Push reactions exist: `PushReaction::Destroy` arms already
  used (plants etc. in `builtin.rs`), but the piston pop path
  currently drops nothing (melon analysis) — egg collection via
  piston needs the shared loot-roll channel, same gap.
- No use-on-block seam: `zc-sim/src/interaction.rs` `try_place`
  handles placement and hard-coded lever toggle only; there is
  no attack-intercept either, so "hit it and it teleports"
  cannot be expressed today.
- No End dimension, ender dragon, exit portal, or particles —
  survival source and teleport feedback both absent.
- Faithful tiles verified present in both sparse clones
  (`dragon_egg.png` in f32 and f64); 1 tile, all faces.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent entirely (state/item/tile) | H | nothing — landable now as creative row |
| 2 | Teleport-on-attack/use absent — identity behaviour | H | use-on-block + attack-intercept seam in sim |
| 3 | Piston/falling collection drops nothing (pop path lootless) | H | shared loot-roll channel (melon/pumpkin) |
| 4 | No survival source (End, dragon, exit portal) | M | dimension + boss wave |
| 5 | Custom tapered model vs inset-box approximation | M | multi-box model system (candle/lever class) |
| 6 | Portal particles + trail absent | L | particle system |
| 7 | Epic rarity / item name colour unrepresentable | L | item rarity field |
| 8 | Explosion always-drops rule | L | explosion drop-decay work |

## 4. Plan (dependency-ordered)

1. **XS row**: append 1 state + item + 1 Faithful tile;
   hardness 3.0, blast 9.0, emission 1, opacity 0, map 29,
   gravity = true, push = Destroy, self-drop, no tool gate.
   Label creative-only until step 3; pin tests for every value.
2. **Collection loop**: land with the shared loot-roll channel
   so piston pop and fall-onto-non-full both pay the item;
   verify falling-landing support predicate matches "less than
   full block tall drops" (torch/bottom-slab cases) rather than
   the generic full-cube/top-slab support rule.
3. **Teleport**: needs the use-on-block seam plus an
   attack-intercept in sim interaction (before mining progress
   starts). Implement centre-weighted destination sampling in
   31×15×31, ground-beneath check, 1,000-attempt cap falling
   back to mineable, gravity re-check after landing, no sound.
   Deterministic RNG from sim seed (replay-safe).
4. **Model**: interim inset box with egg tile (labelled
   approximation, same class Marwan flagged for candle/lever);
   exact tapered multi-box when the custom-model system lands.
   Extents `[verify]` from Mojang model before pinning.
5. **Source**: with the End wave — one egg at 0,0 atop exit
   portal on first dragon defeat only; save flag for
   "egg generated" so respawns never duplicate.
6. **Polish**: portal particles, epic rarity, explosion
   always-drop pin.

## 5. Owner questions

- Land the creative-only row now (step 1) or hold the whole
  block until teleport + collection land together? Recommend
  row now with explicit creative-only label, matching wool/
  concrete precedent — but the teleport *is* the block, so
  holding is defensible.
- `--` criteria: recommend held until teleport + both
  collection routes + gravity pass tests; End source not
  required (creative parity) unless owner wants survival loop.
- Interim inset-box model acceptable, or wait for multi-box
  custom-model wave shared with candle/lantern/lever?
