# command_block — deep analysis

## Headline

Present and partly working — impulse/chain/repeat all execute stored
commands — but the **state semantics are substituted**: Minecraft's
12 states are `conditional × facing`; ours (88–99 impulse, 100–111
chain, 112–123 repeat) are `powered × facing`. `conditional` (run only
if the block behind succeeded) is inexpressible, while `powered` is
not a Minecraft blockstate at all (it is block-entity data). The
command text lives in a viewer-example `HashMap`, not a block entity;
there is no item, no always-active toggle, no success-count tracking,
no comparator output, and one tile is stretched over all six faces
where Minecraft has front/back/side/conditional animated tiles.
Dump-verified identical in 26.1 (block 407, states 9968–9979) and
1.21.11: hardness −1, blast 3,600,000, `filterLight` 15, emission 0,
stack 64, no drops, full cube. Siblings `chain_command_block` (669)
and `repeating_command_block` (668) share the row; this analysis
covers the family, impulse first.

## Minecraft spec

- **States:** `conditional` (bool) × `facing` (6) = 12 per kind.
  Default `conditional=false`, `facing=north`. There is **no
  `powered` blockstate**; powered/auto are block-entity fields.
- **Block entity data:** command string, `powered` (last redstone
  state), `auto` (always active), last execution success count,
  last output text + track-output flag, custom name. Defaults:
  impulse/repeat = Needs Redstone (`auto=false`), **chain = Always
  Active** (`auto=true`).
- **Impulse execution:** runs once on redstone rising edge (or once
  when switched to always-active / placed always-active `[verify
  exact re-trigger rules]`). Holding power does not re-run it.
- **Repeat execution:** runs every tick while powered or
  always-active.
- **Chain execution:** runs in the same tick, immediately after the
  command block behind it (the one whose facing points into it)
  executes, provided it is powered or always-active. Chain order
  follows facing arrows; a chain block not pointed at by an executed
  block does not run from redstone alone.
- **Conditional:** a conditional block runs only if the command
  block behind it (opposite its facing) last executed with success
  count > 0. Conditional changes the front texture (the
  `*_conditional` tile).
- **Execution context:** position = block centre, rotation = facing,
  name `@`, permission level 2, no executing entity. Empty command
  does nothing (success 0) — it does not invent a command.
- **Comparator:** analog output = last success count, capped at 15
  `[verify cap and update timing]`.
- **Chain limit:** `maxCommandChainLength` gamerule, default 65,536
  executions per tick `[verify Java default]`; also
  `commandBlockOutput` / `sendCommandFeedback` gamerules gate chat
  feedback.
- **Access control:** only players with permission ≥2 in Creative
  can place, edit (GUI), or break it; Survival cannot break it
  (hardness −1) and non-ops cannot place it even in Creative
  `[verify exact placement gate]`. No recipe, no loot drop;
  pick-block in Creative gives the item (ctrl-pick copies BE data
  `[verify]`). Item exists (stack 64), obtained via `/give`.
- **Physics:** full cube, opaque, piston-immovable (push reaction
  Block), blast-immune (3.6M), not a redstone conductor for
  strong-power purposes beyond normal solid behaviour `[verify]`,
  spawn surface: mobs can spawn on top `[verify]`, map colour
  `[verify]`, sound group stone `[verify]`, note-block instrument
  bass `[verify]`, flammability 0/0.
- **Textures:** per kind: `*_front`, `*_back`, `*_side`,
  `*_conditional` (conditional front), all animated strips in
  Faithful (`.mcmeta` present in f32/f64 clones, verified). Front
  faces `facing`, back opposite, sides around; the arrow texture
  shows chain direction.

## Current ZaCraftntion behaviour

- **Registry:** states 88–123 = kind × `powered` × facing
  (`crates/zc-registry/src/builtin.rs:1358`, helpers
  `command_block_state/kind/powered/facing`). Props arm
  (`builtin.rs:4615`): blast 3,600,000, push Block, drop None —
  correct. Hardness −1 via `opaque_cube`. Map colour left at
  default 7 `[verify vs Minecraft]`, spawn_surface default.
- **Behaviour** (`crates/zc-behavior/src/command_block.rs`):
  impulse rising-edge trigger, repeat every tick while powered
  (self-reschedule delay 1, priority −3), chain never triggers from
  redstone and only mirrors its powered bit. Power query reuses
  `is_lamp_powered`. This is a fair impulse/repeat approximation —
  but the powered bit is written into the **blockstate**, so every
  power toggle is a world edit + remesh, and the bit occupies the
  slot Minecraft uses for `conditional`.
- **Execution** lives in the viewer example, not a composition
  root: `command_store: HashMap<BlockPos, String>`
  (`crates/zc-render/examples/viewer.rs:133`), edited with the `U`
  key (not right-click GUI), saved via `CommandBlockSave` in
  `zc-save`. `fire_command_block` walks facing chain blocks, cap
  **64**, cycle-guarded; triggers capped 256/frame. Context: name
  `@`, GAMEMASTER permission, centre position, facing rotation —
  close to Minecraft. But: empty store entry defaults to
  `"say command block"` (Minecraft: no-op), chain walk runs
  unconditionally (no conditional check, no success count, chain
  redstone/auto state ignored), and execution success is never
  recorded.
- **Placement:** facing from player look, powered cleared
  (`crates/zc-sim/src/interaction.rs:101`). No permission/Creative
  gate; Survival placement possible if the state is in hand. No
  item row in `zc-items` (grep empty), so `/give command_block`
  cannot resolve; access is via hardcoded hotbar slots only.
- **Meshing:** one tile per kind on all faces
  (`crates/zc-meshing/src/tiles.rs:1163`); bundled Faithful tiles
  are single `command_block.png` / `chain_command_block.png` /
  `repeat_command_block.png` in both packs. No front/back/side
  distinction, no conditional tile, no arrow direction readability,
  animation cropped/absent. Facing is therefore invisible in-world
  — chain direction cannot be read, a real usability defect.
- **Commands available to run:** `zc-commands` subset (help/tp/
  time/gamemode/give/setblock/fill/seed/say + viewer summon).
  Minecraft parity of the *command language* is out of scope for
  this block, but every missing command is a command-block
  behaviour gap in practice.
- **Absent entirely:** conditional, always-active (`auto`),
  success count + comparator output, last-output/track-output,
  gamerules (`maxCommandChainLength`, `commandBlockOutput`),
  permission gating, GUI (conditional/auto toggles, previous
  output), item + `/give`, pick-block data copy.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| State bit | `conditional` | `powered` (wrong semantics) | identity |
| Conditional execution | success-gated | absent | identity |
| Always active | BE `auto`, chain default on | absent; chain always-on by accident | high |
| Command storage | block entity | viewer HashMap | architecture |
| Empty command | no-op, success 0 | runs `say command block` | medium |
| Success count / comparator | recorded, analog out | absent | medium |
| Chain cap | gamerule 65,536 | hard 64 walk + 256 triggers/frame | medium |
| Textures | front/back/side/conditional, animated | 1 tile/kind, facing invisible | high (usability) |
| Item / `/give` | exists | absent, hotbar-only | medium |
| Permission gate | op + Creative to place/edit | none | medium |
| Hardness/blast/push/drop | −1 / 3.6M / Block / none | matches | — |
| Execution context | centre, `@`, perm 2 | centre, `@`, GAMEMASTER | ≈ |

## Plan (dependency-ordered)

1. **State-bit migration decision (owner):** reinterpret the
   existing bit as `conditional` (keys `*_powered` → `*_conditional`)
   and move powered-tracking into BE data. Existing saves with a
   powered block would load as conditional — accept, migrate by
   clearing the bit on load, or version the save. Append-only ids
   make this a semantics decision, not an allocation one.
2. **Block-entity store** (shared seam): command string, `auto`,
   `powered`, success count, last output per position; viewer
   HashMap and `CommandBlockSave` migrate onto it. Save format
   carries the new fields.
3. **Behaviour rework** (`zc-behavior`): impulse/repeat honour
   `auto`; chain executes only when pointed at by an executed
   block and (powered or auto); conditional checks predecessor
   success > 0; record success count; empty command = success 0,
   no invented text. Trigger outcome must carry success back from
   the executor — composition-root contract change.
4. **Tiles:** bundle front/back/side/conditional per kind from
   Faithful f32/f64 (crop animated strips to first frame per
   current policy, or land texture animation); `tile_for_face`
   selects by facing + conditional. Facing becomes readable.
5. **Item + access:** item rows for the three kinds (Creative
   inventory + `/give`), placement/edit permission gate once
   permission levels exist for players; until then document the
   deviation.
6. **Comparator analog output** from success count (needs analog
   source seam shared with daylight detector/target/sculk).
7. **Gamerules:** `maxCommandChainLength` replacing hard 64/256
   caps, `commandBlockOutput` gating feedback — with the gamerule
   system generally, not bespoke.
8. **GUI:** right-click editor with command field,
   conditional/unconditional, needs-redstone/always-active,
   previous output — replaces `U`-key text line; needs use-on-block
   seam + UI text input.

## Architecture blockers

- Block-entity store (shared with chest/furnace/sign/etc.) — the
  command block is currently the *only* BE-like data and it lives
  in an example binary; generalising it is the same seam.
- Executor success feedback into behaviour (triggers are
  fire-and-forget positions today).
- Analog redstone output seam for comparator readout.
- Use-on-block + GUI text input for the editor.
- Player permission levels for place/edit gating.

## Owner questions

- State-bit reinterpretation: accept powered→conditional save
  reinterpretation, clear-on-load migration, or hold until save
  v2? (Recommended: clear-on-load; powered is transient anyway.)
- Chain cap: raise hard cap toward Minecraft's 65,536 now
  (frame-spiral risk on Vega) or wait for gamerules?
- `--` criteria: recommend held until conditional + auto + BE
  storage + directional tiles land; command-language breadth
  explicitly excluded from this block's `--`.

## Uncertainty

Flagged `[verify]` above: exact always-active re-trigger rules,
comparator cap/timing, gamerule default, placement gate details,
map colour, sound group, instrument, spawn surface, conductor
behaviour, ctrl-pick data copy. Dump facts (states, hardness,
blast, filterLight, drops, stack) are verified against local
26.1 + 1.21.11 data; behavioural facts are Wiki/knowledge and
should be pinned against decompiled `CommandBlock` /
`CommandBlockEntity` before implementation.
