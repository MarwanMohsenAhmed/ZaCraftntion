# lapis_ore — deep analysis and exact-parity plan

Status: studied; block landed wave 19 (`b76b52d`, state 596) as a
static row + counted loot. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json`/`items.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Lapis
Lazuli Ore" (accessed 2026-12-25), and the current ZaCraftntion code
cited inline. No new state, tile, or item ids are claimed by this
document; the parent serialises allocation.

## 0. Verdict in one paragraph

The row itself is exact — hardness/blast 3/3, stone-tier pickaxe gate
(wooden and golden correctly refused), uniform 4–9 lapis lazuli
counted loot, map colour 11, stone sound, Faithful tile 133 in both
packs — and it is the first ore whose drop is a *counted material*
rather than a raw item, which the loot arm already handles. What is
missing is everything around it: **lapis never generates** (`ORE_SPECS`
in `zc-terrain` has coal/iron/gold/diamond only), so in survival the
block is unobtainable and the whole lapis chain (enchanting currency,
blue dye, block compaction) is creative-fed; **XP 2–5 does not exist**
(no XP system at all — no orbs, level, HUD, or loot XP channel);
**Fortune/Silk Touch do not exist** (no enchantment context in
`resolve_loot`), and there is **no `zc:lapis_ore` block item**, so
`/give lapis_ore` cannot resolve and a future Silk Touch would have
nothing to drop — the same silent-item class the wave-16 guard caught
for logs, except the guard only covers log forms and recipe keys.
Generation is also the subtle part: Minecraft's triangle batch peaks
at y=0, which is mostly *deepslate* territory, so the plain stone
variant is naturally the rarer sibling; adding lapis to our invented
ore lattice without the two-batch + buried-discard + host-variant
rules would invert that.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:lapis_ore`, block + item, stack 64 | data (block 102, item 76) |
| Block states | **1** (no properties; 26.1 state id 563) | data |
| Hardness | 3 | data + Wiki |
| Blast resistance | 3 | data (`resistance`) + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid, suffocating | data `boundingBox: block` |
| Waterloggable | no | Wiki (full cube, not listed) |
| Flammable | no; does not catch fire from lava | Wiki infobox |
| Map colour | 11 STONE (stone-host ores take host colour; deepslate sibling 59) `[verify]` | convention, as gold/iron analyses |
| Note-block instrument | bass drum | Wiki |
| Sound group | `stone` | Wiki |
| Push reaction | normal | Wiki general |
| Tags | `lapis_ores`, `mineable/pickaxe`, `needs_stone_tool`, `overworld_carver_replaceables` `[verify exact set in Mojang data]` | Wiki data values |
| Renewable | no (finite worldgen; cleric villagers sell lapis lazuli, not ore) | Wiki |

Sibling: `deepslate_lapis_ore` (hardness 4.5, blast 3, map 59,
deepslate sound, identical drops/XP) is a separate block, already
landed beside this one (597); every system below must be shared, and
generation chooses between them by host rock, never by depth alone.

### 1.2 Breaking, tools, drops, XP

- **Stone pickaxe or higher harvests.** Dump `harvestTools` lists five
  pickaxes (stone/iron/diamond/netherite/copper); wooden **and
  golden** are excluded — gold's speed does not buy tier. Hand, wood,
  gold, or wrong tool: block breaks eventually, drops **nothing**, no
  XP.
- Breaking times (JE, seconds): hand 15, wooden 7.5 (no drop), stone
  1.15, copper 0.9, iron 0.75, diamond 0.6, netherite 0.5, golden
  0.375 (no drop). Copper/netherite tools do not exist here yet.
- Without Silk Touch: drops **4–9 lapis lazuli, uniform** (mean 6.5).
  This is a counted material drop, not 1 raw item — lapis has no
  raw/ingot stage.
- **XP: uniform 2–5 points** (mean 3.5) as orbs when mined without
  Silk Touch — the richest per-block XP of the common ores (coal
  0–2). Fortune does not affect XP. Silk Touch suppresses it.
  Explosion destruction drops no XP.
- Fortune multiplies the *whole rolled count* by the ore-bonus
  multiplier `max(0, rand(fortune+2) − 1) + 1`:

  | Fortune | Multiplier distribution | Range | Mean |
  |---|---|---|---|
  | 0 | ×1 | 4–9 | 6.50 |
  | I | ×1 2/3, ×2 1/3 | 4–18 | 8.67 |
  | II | ×1 1/2, ×2 1/4, ×3 1/4 | 4–27 | 11.38 |
  | III | ×1 2/5, ×2/×3/×4 1/5 each | 4–36 | 14.30 |

  (Means cross-checked against the Wiki drop table; note some
  secondary guides cap Fortune III at 27 — that is wrong, ×4 of a
  9-roll gives 36.)
- Silk Touch (stone+ pickaxe): drops the **lapis_ore block item**
  itself, no lapis, no XP. Only survival route to the block.
- Smelting a silk-touched ore (furnace/blast furnace) yields **1**
  lapis lazuli + 0.2 XP `[verify smelt XP]` — strictly worse than
  mining it; exists for completeness, not as a strategy.
- Explosion: loot applies `explosion_decay` — each lapis in the
  rolled count survives with probability `1/power` independently
  `[verify per-item vs per-stack application in Mojang loot data]`.

### 1.3 Natural generation

Two batches per chunk, all Overworld biomes:

1. **Triangle batch:** 2 attempts/chunk, vein size 0–10 `[verify:
   configured size 7 with blob shrinkage]`, y −32..32, triangular
   peak at **y=0**.
2. **Buried batch:** 4 attempts/chunk, same sizes, y −64..64
   uniform, **discard-on-air-exposure** — any ore cell that would be
   exposed to air does not generate, so this batch is only found by
   tunnelling, never by cave-walking.

Host rocks: stone, andesite, diorite, granite, tuff (JE), deepslate.
Replacing deepslate yields `deepslate_lapis_ore`; every other host
yields plain `lapis_ore`. Because the deepslate transition sits at
y 8..0, the y=0 peak is mostly deepslate-hosted: **the plain variant
is the minority form in a real world**, concentrated in the triangle
tail above y≈8 and the buried batch's upper half. Any generation
that places plain lapis_ore by depth band alone (or at the peak)
inverts the sibling ratio.

### 1.4 What the drop feeds

Lapis lazuli is enchanting currency (1–3 per table operation), blue
dye, armour-trim material, and compacts 9⇄1 with `lapis_block`.
None of those consumers exist here yet except the compaction recipes
(landed wave 19); the item is currently a dead-end material, which is
fine for the block row but means `--` cannot be judged on use.

## 2. Current ZaCraftntion behaviour

| Aspect | State | Evidence |
|---|---|---|
| Registry row | State 596 `zc:lapis_ore`, `opaque_cube(…, 3.0, Pickaxe)` | `crates/zc-registry/src/builtin.rs:1998`, const `:134` |
| Props | blast 3.0, map 11, Stone sound, `tool_tier = Stone`, `requires_correct_tool`, `drop = zc:lapis_lazuli` | `builtin.rs:2247` arm shared with deepslate sibling (59/Deepslate per-key) |
| Harvest gate | `can_harvest`: pickaxe tag + tier ≥ Stone; golden pickaxe is tier Wood here, so correctly refused | `crates/zc-items/src/lib.rs:485` |
| Break ticks | stone 23 (1.15 s), iron 15, diamond 12, wood 150 no-drop, hand 300 — all match §1.2 for existing tools | `break_ticks` `lib.rs:498`, speeds 4/6/8/2 |
| Loot | uniform `4 + next_bounded(6)` lapis, gated by `can_harvest`; deepslate sibling shares arm | `lib.rs:540` |
| Item | `zc:lapis_lazuli` material exists; **no `zc:lapis_ore` block item** (nor deepslate) | `lib.rs:353`; items list has only lazuli + `lapis_block` |
| Texture | Tile 133, Faithful 32x+64x `lapis_ore.png` bundled, no tint | `crates/zc-meshing/src/tiles.rs:276`, `resource_pack.rs:218` |
| Generation | **Absent** — `ORE_SPECS` is coal/iron/gold/diamond only; no deepslate host layer exists to choose the sibling | `crates/zc-terrain/src/features.rs:265` |
| XP | Absent system-wide; `resolve_loot` returns items only, no XP channel | `lib.rs:518` signature |
| Fortune/Silk | Absent; no enchantment field on `ItemDef`/stacks, comment defers it | `lib.rs:517` |
| Explosion loot | TNT destruction resolves no mining loot at all, so no decay question yet | `resolve_loot` callers: viewer mining + leaves decay only |
| Tests | **Zero tests name lapis** — count bounds, tier refusal, and sibling parity all unpinned | grep over `crates/*/tests` |

One latent trap: `props.drop = Some("zc:lapis_lazuli")` is only a
fallback identity — the counted arm in `resolve_loot` is the real
loot. Any future consumer that reads `props.drop` directly
(explosion loot, piston-crush, command loot) would silently yield
exactly 1 lapis instead of 4–9. Same shape as nether gold; the fix
belongs in the loot-channel design, not in this row.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No natural generation; survival-unobtainable, lapis chain creative-fed | **High** | zc-terrain ore features |
| 2 | XP 2–5 absent (no orbs/level/HUD/loot channel) | High (shared) | XP core |
| 3 | Fortune multiplier + Silk Touch absent (no enchantment context) | High (shared) | zc-items loot context |
| 4 | No `zc:lapis_ore`/`zc:deepslate_lapis_ore` block items: `/give` unresolvable, Silk has no drop target, guard test doesn't cover ore items | Medium, XS fix | zc-items |
| 5 | `props.drop` single-item fallback trap for future loot consumers | Medium | loot design |
| 6 | No furnace smelt 1 lapis (silk ore) | Low (shared) | furnace wave |
| 7 | Explosion decay unmodelled (no explosion loot at all) | Low (shared) | zc-behavior TNT |
| 8 | Enchanting/dye/trim consumers absent; item dead-ends | Low (shared) | later systems |
| 9 | Zero lapis tests | Medium, XS | zc-items tests |
| 10 | Map colour 11 is convention, not Mojang-verified | Low | verification pass |

## 4. Exact-parity plan (dependency order)

1. **XS, now:** append `block_item` rows for `zc:lapis_ore` and
   `zc:deepslate_lapis_ore` at ITEMS end (append-only ids), and
   extend the key-resolution guard: every ore def's base key and
   every `props.drop` key resolves via `item_by_key`. Pins: loot
   count ∈ 4..=9 over forced RNG bounds (0→4, 5→9), wood/gold/hand
   loot empty, stone loot non-empty, break ticks 23/150/300,
   deepslate sibling identical loot with hardness 4.5.
2. **Generation (with ore-feature wave, not alone):** two batches
   exactly as §1.3 — triangle 2/chunk y −32..32 peak 0, buried
   4/chunk y −64..64 discard-on-air-exposure, host set
   {stone, andesite, diorite, granite, tuff, deepslate} with
   deepslate host → deepslate variant. Requires deepslate/tuff host
   stratification first; do **not** add lapis to the current
   invented lattice (`features.rs:265`) as a depth band — it has no
   buried-discard, no host mapping, and would put plain ore at the
   y=0 peak where Minecraft puts mostly deepslate ore. Exact
   attempt/size parameters from Mojang worldgen data, not guessed.
3. **XP core (shared):** `BlockProps.xp_range` or loot-table XP
   channel; lapis = uniform 2–5, suppressed by Silk, unaffected by
   Fortune, none on explosion. Same channel serves coal 0–2 and
   the other XP ores; lapis is the pin that proves the range is
   per-block data, not a constant.
4. **Enchantment context (shared):** `resolve_loot` gains held-stack
   enchantments; Fortune applies the §1.2 multiplier to the rolled
   count (not a re-roll, not +count), Silk returns the block item
   and suppresses XP. Lapis + nether gold are the counted-drop
   pins; coal/diamond are the single-drop pins.
5. **Furnace + explosion (shared):** smelt silk ore → 1 lapis;
   explosion loot through the same counted channel with
   `explosion_decay` per item at `1/power`, which also retires the
   `props.drop` fallback trap (gap 5) by making counted loot the
   only path.

`--` recommendation: not yet. The row is exact, but a block that
cannot occur in survival and drops no XP is not "like Minecraft" at
family criteria. Award `--` when generation (step 2) + XP (step 3)
land, with Fortune/Silk/furnace as recorded shared deferrals — or
earlier only if the owner explicitly adopts cube/core criteria for
ores, decided once for all of them.

## 5. Owner questions

1. Add the two ore block items + guard extension now (XS), or batch
   with the next ore wave? (Recommend now — `/give` and Silk target.)
2. Generation: wait for Mojang worldgen data + deepslate
   stratification, or interim lattice band knowing it inverts the
   plain/deepslate ratio at the peak? (Recommend wait; interim lapis
   in stone at y=0 teaches the wrong world.)
3. `--` scope for ores: hold for generation+XP (recommended), or
   family criteria with those as deferrals like the log families?
4. Accept map colour 11 by host convention pending a Mojang
   registration-data pass, same as gold/iron `[verify]`?

## 6. Uncertainty

Flagged inline: map colour provenance, exact tag set, vein size
0–10 vs configured 7, smelt XP 0.2, explosion-decay application
granularity. Drops 4–9, XP 2–5, stone-tier gate incl. golden
exclusion, Fortune means, and the two-batch generation shape are
Wiki + dump verified. Nothing above is invented; where Mojang data
is needed it says so.
