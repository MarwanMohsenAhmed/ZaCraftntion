# Vault — deep analysis

Block: `minecraft:vault` (normal + ominous are one block, split
by the `ominous` state bit, not two block ids). ZaCraftntion:
**absent entirely** — no state, item, tile, recipe, or behaviour
arm names it (`grep vault crates/` hits only cave-generation
comments in `zc-terrain`). Allocation needed, counts only, no
ids claimed: **32 states / 1 item / 16 tiles**. Faithful tiles
verified present in both local clones (f32 + f64): the 16
`vault_{front,side,top,bottom}_{off,on,ejecting}{,_ominous}`
combinations that actually exist as files (front/side have
off/on/ejecting, top has plain/ejecting, bottom plain — each
×2 for ominous).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **32 states**: `facing` (north/south/west/east) × `ominous`
  (bool) × `vault_state` (inactive/active/unlocking/ejecting).
  Dump: 26.1 block 1158, states 29669–29700, default 29673;
  1.21.11 block 1156, states 29467–29498. Identical rows in
  both versions. Default: facing north, ominous false,
  inactive. Placed facing = **toward the placer** (face looks
  at you), the inverted convention shared with carved pumpkin,
  opposite of piston.
- **Static row**: hardness **50.0**, blast resistance **50.0**
  (not obsidian-class 1200 — TNT-resistant in practice via the
  blast cutoff, but do not clone obsidian's numbers), stack 64,
  `filterLight` 1 (partially transparent: light passes with
  opacity 1, full-cube collision, does not suffocate like a
  solid cube — same class as trial spawner), non-flammable,
  does not catch fire from lava, map colour **11 STONE**,
  note-block instrument **bass drum**.
- **No tool, no drop**: no effective tool; breaking takes
  75.05 s by hand in JE and **drops nothing, even with Silk
  Touch**. Obtainable only via Creative inventory, pick block,
  or commands. Dump `drops: []` confirms. Any implementation
  that lets it drop itself in Survival is wrong.
- **Pistons**: cannot be pushed or pulled (`PushReaction::Block`
  class, like obsidian/crying obsidian) despite blast 50.
- **Light is state-dependent**: inactive emits **6**, active
  and ejecting emit **12**; unlocking emission `[verify]`
  (dump `emitLight: 6` is the default-state value only). This
  needs per-state emission in the registry row, not one number.
- **Activation (proximity identity)**: when a player who has
  not unlocked this vault comes within **3.0 blocks**, it
  becomes `active`: flame particles inside, orange particle
  stream from that player to the keyhole, small particles
  sucked into the front. It returns to `inactive` when no
  un-unlocking player remains within **4.0 blocks** (hysteresis
  3.0 on / 4.0 off — do not collapse to one radius; snapshot
  NBT defaults activation 4 / deactivation 4.5 were retuned
  before release, Wiki 3.0/4.0 is current `[verify decompiled]`
  when implementing). Spectator/creative players do not count
  `[verify]`.
- **Idle display**: while active it cycles a displayed item
  inside the cage **once per second**, each pick random from
  the loot table. The display sequence is explicitly unrelated
  to the ejection rolls — timing an unlock to the display
  gains nothing; an implementation must roll independently.
- **Unlocking**: use a **trial key** on a normal vault (or an
  **ominous trial key** on an `ominous=true` vault; wrong key
  type does nothing and is not consumed). The key is consumed
  (the vault "eats" it) even in the sense that the keyhole
  closes: state → `unlocking`, **14 ticks** later → `ejecting`
  and the top visibly opens. The unlocking player is recorded
  at unlock time, before ejection finishes.
- **Ejection**: **2–5 stacks**, one stack at a time out of the
  top, **20 ticks (1 s) delay before each stack**, particle
  burst per stack, briefly previewing the next stack inside.
  After the last stack, 20 more ticks → `inactive`. Loot is
  three pools: 1–3 common sets, **80%** chance of a rare set
  in JE (20% Bedrock — clone trap), else an extra common set
  (up to 4 common), **25%** chance of a unique set. Normal
  table `trial_chambers/reward`, ominous table
  `trial_chambers/reward_ominous` (heavier: enchanted diamond
  gear, heavy core 7.5%-class unique `[verify exact weights
  from loot-table JSON, do not transcribe from Wiki prose]`).
- **Per-player memory (the identity)**: each vault remembers
  up to **128 unique players** who unlocked it; a remembered
  player can never unlock it again (no key consumed, no
  activation stream). Player 129 evicts the oldest remembered
  player, who becomes able to unlock again — so vault loot is
  functionally renewable with enough players. Unlimited total
  unlocks across players. This is block-entity state keyed by
  player UUID, persisted in the save.
- **Block entity config** (mapmaking surface): NBT `config`
  holds `loot_table`, `key_item` (item + count/components
  compared), activation/deactivation/connected-particles
  ranges; `server_data` holds the rewarded-player list and
  ejection state; `shared_data` holds display item. Trial
  chamber vaults are just preconfigured instances. A parity
  implementation needs at least loot-table + key-item config,
  or every future structure/map use is hard-coded.
- **Generation**: trial chambers only — rooms with trial
  spawners plus the entrance, on pedestals of waxed cut copper
  + cut copper slabs; ominous vaults in the ominous variant
  rooms. No recipe, not renewable as an item.
- **Negatives pinned**: no redstone output (no comparator
  read), does not conduct like a solid cube (filterLight 1),
  not waterloggable, key use on an already-unlocked-for-you
  vault consumes nothing, breaking mid-ejection drops nothing
  and the pending loot is lost `[verify]`, explosion destroys
  it only at very high power and still drops nothing.

## 2. Current ZaCraftntion behaviour

- Nothing. No registry row (registry is at 865 states,
  `BUILTIN_COUNT`), no item (no `trial_key` /
  `ominous_trial_key` either), no tiles copied into the packs,
  no behaviour. `docs/blocks/BLOCK-LIST.md` line 1177 lists
  `vault` unmarked.
- Every system it needs is absent or partial:
  - **Block entities**: no BE store exists at all (shared
    blocker with dispenser/chest/furnace/sign/spawner). The
    128-player list, ejection queue, and config have nowhere
    to live; save format v1 has no BE section.
  - **Use-on-block seam**: `zc-sim` `try_place` hard-codes the
    lever toggle; there is no held-item use dispatch, so a key
    cannot be consumed on a block.
  - **Player identity**: single-player viewer, no UUID
    concept; "once per player" is currently meaningless
    without at least a stable per-save player id.
  - **Loot tables**: loot is hand-armed per block in
    `resolve_loot`; there is no weighted-pool loot-table
    engine, and most vault loot items (wind charge, ominous
    bottle, heavy core, trims, discs, enchanted gear) do not
    exist as items, let alone per-stack enchantment payloads.
  - **Particles**: no particle engine; the activation stream
    and ejection bursts are half the block's readability.
  - **Proximity ticking**: behaviour cannot see entities, so
    the 3.0/4.0 activation check has no home; needs the same
    entity-aware active-BE tick the furnace wants.
  - **Structures**: no trial chambers, no trial spawner (its
    sibling, also absent), so no survival source for vaults
    or keys.
  - **Per-state emission + facing tiles**: meshing has no
    facing-rotated front/side tile selection for a cube with a
    distinct front (carved pumpkin has the same hole), and
    registry emission is per-def, so 32 defs can carry it —
    but only if allocated as 32 real states, not one inert
    cube.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | 32 (facing×ominous×4) | 0 | identity |
| Hardness/blast | 50/50, no drop ever | absent | row |
| Light | 6 inactive / 12 active+ejecting | absent | row |
| Activation | 3.0 on / 4.0 off, per-player | no entity-aware tick | identity |
| Unlock | key consumed, 14-tick unlocking | no use seam, no keys | identity |
| Ejection | 2–5 stacks, 20-tick cadence | no loot engine/items | identity |
| Memory | 128 UUIDs, FIFO eviction, saved | no BE, no UUID, no save section | identity |
| Display item | cycles 1/s while active | no BE render/particles | visual |
| Config | loot table/key/ranges in NBT | hard-coded loot arms only | architecture |
| Source | trial chambers | no structures/spawner | survival |
| Push | immovable | n/a until row lands | row |

## 4. Dependency-ordered plan

1. **Hold the inert row.** Landing a 50/50 emissive cube now
   would fake parity exactly like the candle/lever class
   Marwan flagged: it would sit there, drop itself or not,
   and never activate. If a creative-only row is wanted for
   building, land all 32 states with correct facing tiles,
   per-state emission, `drop = None`, push Block, map 11 —
   labelled creative-only in the report, never `--`.
2. **Block-entity store + save v2** (shared wave with
   chest/dispenser/furnace): plain-data BE keyed by position,
   tagged save section, replay hash includes it. Vault BE =
   config (loot table id, key item, ranges) + rewarded UUID
   ring (cap 128) + ejection queue/timers + display item.
3. **Player identity**: stable UUID per save (single-player
   gets one persisted id) so once-per-player is testable
   before multiplayer exists.
4. **Use-on-block seam** in `zc-sim` (shared with door/bed/
   candle/axe-strip): held-item dispatch, sneak-bypass, key
   consumption only on valid unlock.
5. **Loot-table engine**: weighted pools with rolls, count
   ranges, and the common/rare/unique composition; trial
   reward tables as data. Needs the missing loot items and
   per-stack payload (enchants) — until then ejection can
   only pay the subset that exists, which must be stated,
   not silently substituted.
6. **Entity-aware active tick**: activation scan (3.0/4.0
   hysteresis, un-unlocking players only), unlocking 14-tick
   and ejection 20-tick timers, display cycling 20 ticks.
   Deterministic seeded RNG per vault for display vs ejection
   rolls kept independent.
7. **Trial key items + trial spawner + trial chambers**
   generation for a survival source; ominous variant wiring
   (ominous key, ominous table, blue particles `[verify]`).
8. **Particles + display-item rendering** inside the cage;
   facing-correct front tile in meshing (shared with carved
   pumpkin/jack o'lantern facing wave).

## 5. Owner questions

- Land the labelled creative-only 32-state row early for
  building, or hold until BE + use seam make it a real vault?
  (Recommended: hold behaviour, row only if he wants it for
  builds.)
- `--` criteria: recommended held until activation + unlock +
  ejection + 128-player memory + save persistence land;
  particles/display polish and trial-chamber generation can
  trail.
- Single-player UUID: persisted random id per save vs fixed
  id — affects whether deleting/recreating a world resets
  vault memory (Minecraft: new world, new vaults, moot;
  same world rejoin keeps memory either way).
- Loot subset honesty: eject only existing items until the
  full item/enchant set exists, or hold ejection until the
  table can pay in full?
