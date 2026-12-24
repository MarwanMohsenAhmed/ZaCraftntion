# R7b Brief: command block triggers in `zc-behavior`

You are Neon. Extend the REAL crates/zc-behavior in the package.
Registry guide documents the new command-block states: ids 88..=123,
layout 88 + kind*12 + powered*6 + facing, kind 0=impulse 1=chain
2=repeat, helpers command_block_state/is_command_block/
command_block_kind/command_block_powered/command_block_facing,
hardness -1. Viewer/commands execution wiring is Muse's job after;
your job is the behavior trigger surface only. Do not depend on
zc-commands (one-way boundary from the R6/R7 roasts).

## Pinned v1 semantics

- Add `triggers: Vec<BlockPos>` to BehaviorOutcome (default empty).
  A trigger means: composition root must execute the command stored
  for that block this tick. Document caps: at most 1 trigger per
  scheduled update; neighbor_changed never triggers directly.
- Command blocks are redstone-reactive: neighbor_changed schedules
  them, update_delay = 1 tick, priority -3 (after piston -4, before
  fluid 0; document ordering vs TNT explosion 0).
- Power query: reuse is_lamp_powered (adjacent source / wire > 0 /
  strongly powered solid). Command blocks must NOT conduct redstone
  (exclude from is_redstone_conductor like lamps/pistons) and must
  not be popped/pushed/destroyed: piston immovable and TNT survival
  already follow from hardness -1; verify with tests.
- Impulse: rising edge only. Powered && !powered_bit -> set powered
  variant (edit) + trigger. !Powered && powered_bit -> clear bit
  (edit, no trigger). Steady state: no edits, no trigger, no
  reschedule.
- Repeat: powered -> trigger every update, ensure powered bit set
  (edit if needed), reschedule self delay 1. !Powered -> clear bit
  if set, no trigger, no reschedule.
- Chain: behavior never triggers chain blocks from power; it only
  mirrors the powered bit (edit on change) so state stays honest.
  The composition root fires chain blocks when the block behind
  (pos - facing) triggers, walking facing with a cap. Document this
  contract in the guide. Chain blocks still schedule on neighbor
  change so the bit mirrors.
- Wake-ups: powered-bit edits wake reactive neighbours like other
  state swaps (lamp pattern) without infinite loops; a command block
  powering nothing must settle: lever on -> impulse triggers once,
  queue empties. Repeat + lever on -> exactly one trigger per tick,
  bounded queue. Two repeat blocks facing each other settle to
  1 trigger/tick each. Impulse feeding wire into itself through a
  conductor must not oscillate (it does not conduct; prove it).
- Borders/unloaded: never write/schedule across; missing chunk =
  empty outcome. Determinism unchanged. Existing fluid/falling/
  redstone/TNT/piston tests pass unchanged (BehaviorOutcome gains a
  field; update constructors in crate, keep public shape documented).

## Tests required

- Impulse rising edge once, held power no retrigger, depower clears
  bit, second rising edge triggers again.
- Repeat triggers per tick while powered (count exact over N ticks
  through a manual queue drain), stops on depower.
- Chain mirrors bit, never triggers from power.
- Lever -> wire -> impulse; strong power through solid triggers;
  command block does not conduct (wire beyond it stays 0).
- Piston cannot push it; TNT beside it leaves it intact.
- Queue settles for impulse; bounded for repeat; border clip.
- Caps: triggers <= 1 per update; edits/schedules within documented
  bounds (extend cap constants honestly if needed).

## Deliverable

ONE zip zacraftntion-r7b-command-block.zip: crates/zc-behavior,
updated docs/guides/zc-behavior.md, design note, R7B-REPORT.md
(semantics as implemented, caps, exact fmt/clippy/test/bench, zip
size + SHA-256). Edition 2021, forbid unsafe, zero deps, English.
Delete target/, publish nothing. Bench repeat-trigger tick.
