# ancient_debris — deep analysis and exact-parity plan

Status: studied. The block landed concurrently with this analysis
(state 831, with `netherite_block` 832, currently uncommitted
parent work) as a static cube row plus block item and Faithful
tiles. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json`/`items.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Ancient
Debris" (accessed 2026-12-26), and the current ZaCraftntion code
cited inline. No ids are claimed by this document beyond the
landed row.

## 0. Verdict in one paragraph

The landed cube is close but not exact, and the block's identity
is entirely absent. Correct already: one state, hardness **30**,
blast resistance **1,200**, opaque full cube, diamond-tier
pickaxe gate, self-drop, stack-64 block item, top/side Faithful
tiles in both packs, normal piston push reaction, and survival
of the current TNT model (its blast cutoff is `< 100`). Wrong
already: **map colour landed as 26; Minecraft is 29
COLOR_BLACK**, and sound is generic `Stone` instead of the
dedicated `ancient_debris` sound type. Missing around it:
**there is no Nether dimension or ancient-debris generation**,
no bastion loot, **no furnace/blast furnace, no
`netherite_scrap` or `netherite_ingot` item**, no netherite
tools/armour or smithing upgrade chain, and the dropped item is
not fire/lava-immune and does not float on lava — in fact the
generic item-drop path currently applies lava damage to it.
Ancient debris is therefore creative/give-only and, once
obtained, a dead end.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:ancient_debris`, block + item, stack 64 | data (26.1 block 916, item 82) |
| Block states | **1** (no properties; 26.1 state 21819, 1.21.11 state 21617) | data, both versions |
| Hardness / blast | **30 / 1,200** (obsidian-class blast resistance) | data + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid, suffocating | data `boundingBox: block` |
| Waterloggable / flammable | no / no; does not catch fire from lava | Wiki infobox |
| Map colour | **29 COLOR_BLACK** | Wiki infobox |
| Note-block instrument | **harp** in Java Edition (Bedrock bass drum is the clone trap) | Wiki infobox |
| Sound group | dedicated `ancient_debris` sound type | Wiki sounds |
| Push reaction | normal — blast-proof **and piston-movable**, the combination used in tunnel bores | Wiki usage |
| Tags | `mineable/pickaxe`, `needs_diamond_tool` | Wiki data values |
| Renewable | no (finite Nether generation + bastion loot) | Wiki |

### 1.2 Breaking, tools, drops, XP

- **Diamond pickaxe or better harvests.** Dump `harvestTools`
  lists exactly two pickaxes in both versions: diamond and
  netherite. Hand, wooden/stone/copper/iron/golden pickaxe, or
  any wrong tool breaks it eventually and drops **nothing**.
- Breaking times (JE): hand **150 s**, wooden pickaxe 75,
  stone 37.5, copper 30, iron 25, golden 12.5 (all no drop),
  diamond **5.65 s** (113 ticks), netherite **5 s** (100
  ticks). These follow the standard formula; the diamond row
  is the one players feel — ancient debris is slow even with
  the correct tool.
- Correct mining drops **the ancient debris block item itself,
  exactly 1**. There is no raw/scrap drop at mining time.
- **Fortune does nothing** to the count and **Silk Touch
  changes nothing** (the normal drop is already the block).
  Do not sweep this ore into a generic Fortune ore-bonus arm.
- **No mining XP.** XP arrives only at smelting: **2 XP** per
  scrap taken from a furnace/blast furnace output.
- Explosion: blast resistance 1,200 makes it immune to normal
  explosions (TNT, beds, respawn anchors, creepers, ghast
  fireballs, wither skulls in ordinary play). This immunity
  is what makes blast mining work: the explosion clears
  netherrack (0.4) and leaves the debris standing. It is
  still piston-movable, unlike obsidian/bedrock-class blocks.

### 1.3 Natural generation — hidden scatter ore, Nether only

Ancient debris generates only in the Nether, in all five Nether
biomes, as **scatter ore that is never naturally exposed to
air**. It can replace only **netherrack, basalt, and
blackstone** in Java Edition. Java generation per chunk is up
to two clusters:

- one cluster of **0–3** blocks with a triangle distribution
  over **y 8–24**, peaking around **y 16**;
- one additional cluster of **0–2** blocks distributed evenly
  over **y 8–119**.

Average yield is about **1.65 blocks per chunk** (Wiki marks
the figure as needing testing; the 1.16.5-era figure is 1.56),
with a normal maximum of 5. The never-exposed-to-air rule is
identity, not decoration: debris is essentially never visible
on a cave wall, so finding it means digging or blast mining
near y 15–16, below the lava sea. A generation pass that
places it on exposed surfaces, in the Overworld, or inside
stone/deepslate teaches the wrong game.

Bastion remnant chests are the second source, rolled
separately for stacks of 1 and 2: hoglin-stable chest 1 at
12% and 2 at 5%; treasure chest 1 at 24.5% and 2 at 10.3%;
generic chest 1 at 13.5% (Java figures from the Wiki loot
table).

### 1.4 Smelting and the netherite chain

Ancient debris has exactly one use: smelting. In a furnace or
blast furnace, **1 ancient debris → 1 netherite scrap + 2
XP** (blast furnace at double speed, as with other ores).
Then **4 netherite scrap + 4 gold ingots → 1 netherite
ingot** (shapeless). Netherite ingots feed smithing-table
upgrades of diamond gear (with the netherite upgrade template
from bastions), lodestone crafting, and compaction into a
block of netherite (9 ingots ⇄ 1 block). Obtaining ancient
debris in the Nether also grants the "Hidden in the Depths"
advancement.

Item-form identity: the ancient debris **item floats on lava
and is completely immune to fire/lava** (the netherite-item
property, shared with scrap, ingots, and netherite gear).
Dropping it in lava is safe; it bobs on the surface for
retrieval instead of burning.

## 2. Current ZaCraftntion behaviour

| Aspect | State | Evidence |
|---|---|---|
| Registry row | State 831 `zc:ancient_debris`, `opaque_cube(…, 30.0, Pickaxe)`; sibling `netherite_block` 832 at hardness 50 | `crates/zc-registry/src/builtin.rs:2803`, const `:664` |
| Props | blast 1,200, **map 26 (wrong; Minecraft 29)**, generic Stone sound (dedicated type absent), `tool_tier = Diamond`, `requires_correct_tool`, default normal push | `builtin.rs:3736` |
| Harvest gate | pickaxe tag + tier ≥ Diamond; hand/wood/stone/iron/gold correctly refused; netherite tools do not exist, so the second dump pickaxe is untestable | `can_harvest`, `crates/zc-items/src/lib.rs:769` |
| Break time | generic `break_ticks`: diamond `ceil(30×30/8)` = 113 ticks = 5.65 s exact; iron no-drop `ceil(30×100/6)` = 500 ticks = 25 s exact | `lib.rs:782` |
| Loot | schema self-drop ×1 when harvestable, empty otherwise; no Fortune/Silk arm, which happens to match Minecraft here | `resolve_loot`, `lib.rs:803` |
| Items | block items for debris and netherite block; **no `zc:netherite_scrap`, no `zc:netherite_ingot`, no netherite tools/armour** | `lib.rs:636` |
| Recipes | **none** — no scrap/ingot chain (no scrap item), no 9 ingots ⇄ netherite block compaction despite the block existing | grep `netherite` in `lib.rs` |
| Texture | Tiles 357 top / 358 side, Faithful 32x+64x bundled, face mapping top/bottom vs sides, no tint | `crates/zc-meshing/src/tiles.rs:745,1319`; `resource_pack.rs:442` |
| Explosion | survives current TNT: destruction requires blast resistance `< 100`; piston class movable via default `PushReaction::Normal` | `crates/zc-behavior/src/tnt.rs:99`, `piston.rs:100` |
| Generation | **Absent** — no Nether dimension, no Nether terrain/biomes, terrain ore lattice is Overworld coal/iron/gold/diamond only; no bastions or structure loot | `crates/zc-terrain/src/features.rs:265` |
| Smelting | Absent system-wide; no furnace/blast furnace, so debris cannot become scrap and the 2 XP has nowhere to land | shared furnace wave |
| Item in lava | **Wrong**: item drops take generic `LAVA_DAMAGE_PER_TICK` with no fire-immunity flag on `ItemDef`, and item physics has no lava-float behaviour | `crates/zc-entities/src/store.rs:686` |
| Advancement | No advancement system; "Hidden in the Depths" unrecorded | shared |
| Tests | **Zero tests name ancient debris** — gate refusal, 113-tick diamond break, blast survival, piston mobility unpinned | grep over `crates/` |

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Map colour 26 vs Minecraft **29 COLOR_BLACK** — XS data bug in the landed arm | Medium, XS fix | zc-registry |
| 2 | No Nether dimension/terrain, so no generation: two scatter clusters (0–3 triangle y 8–24 + 0–2 uniform y 8–119), never exposed to air, hosts netherrack/basalt/blackstone only. Survival-unobtainable | **High** (shared) | dimension + zc-terrain |
| 3 | No furnace/blast furnace and no `netherite_scrap` item: the block's only use does not exist; 2 smelt XP waits on furnace + XP core | **High** (shared) | furnace wave + zc-items |
| 4 | No `netherite_ingot`, ingot recipe (4 scrap + 4 gold), compaction 9 ⇄ netherite block, smithing upgrades, netherite tools/armour — whole consumer chain absent | High (shared) | zc-items + smithing |
| 5 | Item form burns/sinks in lava instead of floating fire-immune; needs a fire-immune item flag shared by the netherite family plus lava buoyancy for item drops | Medium (shared) | zc-items schema + zc-entities |
| 6 | No bastion remnants or chest loot (stacks of 1/2 at the pinned chances) | Medium (shared) | structures |
| 7 | Dedicated `ancient_debris` sound type absent (generic Stone); no audio engine yet | Low (shared) | schema + audio |
| 8 | Zero pin tests: diamond gate, break ticks, blast survival + piston-movable pair | Medium, XS | zc-items / zc-behavior tests |
| 9 | Explosion model is a radius sphere with blast `< 100` cutoff, no shielding/falloff/drop decay; debris survival is correct by cutoff, blast-mining crater shape is not Minecraft's | Medium (shared) | zc-behavior TNT |
| 10 | No advancement system ("Hidden in the Depths") | Low (shared) | advancements |

## 4. Exact-parity plan (dependency order)

1. **XS, now:** map colour 26 → **29**; pin tests — iron/gold/
   hand loot empty, diamond loot exactly 1 debris, diamond
   break 113 ticks, iron break 500 ticks, TNT-adjacent debris
   survives while netherrack clears, piston pushes debris
   (the blast-proof-but-movable pair is the identity test).
   Record the negatives in the same tests: Fortune/Silk do
   not change the drop, mining XP is zero.
2. **Furnace wave (shared):** `zc:netherite_scrap` and
   `zc:netherite_ingot` items; smelting row ancient debris →
   scrap, 2 XP, blast-furnace eligible; shapeless recipe
   4 scrap + 4 gold ingots → netherite ingot; compaction
   9 ingots ⇄ netherite block. This makes creative-obtained
   debris useful before the Nether exists, without faking a
   survival source.
3. **Item fire-immunity (shared):** `fire_immune` flag on
   `ItemDef`, set for debris/scrap/ingot/netherite gear;
   item-drop lava handling skips damage for flagged items and
   applies upward buoyancy so they float on the lava surface
   instead of sinking. Pin with a drop-in-lava test.
4. **Nether dimension + generation (shared, the big one):**
   Nether terrain with netherrack/basalt/blackstone hosts,
   then scatter-ore placement with the two Java clusters
   (0–3 triangle y 8–24; 0–2 uniform y 8–119), the
   never-exposed-to-air rejection, and host restriction.
   Do not interim-place debris in Overworld stone — a wrong
   source is worse than a recorded absence. Validate density
   statistically over seeded chunks (mean ≈1.6/chunk, max 5,
   zero air-exposed).
5. **Bastions + smithing (shared, later):** bastion chest
   loot rolls for stacks of 1/2 at the pinned chances;
   smithing table with netherite upgrade template; netherite
   tool/armour tier (speed 9, durability 2031 for tools),
   which also makes the dump's second harvest pickaxe real.
6. **Sound/instrument (shared):** dedicated
   `SoundGroup::AncientDebris` when the audio wave lands;
   instrument is harp (Java default), so no per-block
   instrument data is needed beyond not copying Bedrock's
   bass drum.

`--` recommendation: not yet. The cube row is one map-colour
fix from exact, but an ore that never generates, cannot be
smelted, and whose item burns in lava is not "like Minecraft"
at family criteria. Award `--` when generation (step 4) +
smelting chain (step 2) + item fire-immunity (step 3) land,
with bastions/smithing/sound as recorded shared deferrals — or
earlier only under an explicit owner cube/core criteria
decision applied to all Nether ores at once.

## 5. Owner questions

1. Map-colour fix + pin tests now (XS), or batch with the
   next audit-fix wave? (Recommend now — same silent-data
   class as the wool/clay colours.)
2. Does the furnace wave pull the scrap/ingot items and
   recipes in immediately (recommended — debris and the
   netherite block are already landed and dead-end), or wait
   for the Nether dimension?
3. Item fire-immunity + lava float as its own small wave
   (recommended — it also fixes scrap/ingot/gear later), or
   folded into the furnace wave?
4. `--` scope for Nether ores: hold for generation +
   smelting (recommended), or family criteria with those
   deferred?

## 6. Uncertainty

Flagged inline: the ≈1.65-per-chunk average (Wiki itself
marks it needs-testing; cluster parameters are the pinned
contract, the average is a validation target). Hardness 30 /
blast 1,200, diamond-only gate, self-drop, map 29, harp
instrument, both generation clusters with host and
air-exposure rules, bastion chances, smelt 1 → scrap + 2 XP,
and item lava-float/fire-immunity are dump- or Wiki-verified.
Current-tree claims (state 831, map 26, tiles 357/358, lava
damage path) were read from the working tree on 2026-12-26;
the row was uncommitted concurrent parent work at analysis
time and may move before commit.
