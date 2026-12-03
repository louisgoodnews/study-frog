---
id: BUG-0027
type: bug
title: "The Memory HUD keeps counting after the game is won"
status: fixed
resolution: fixed
severity: major
priority: medium
epic: EPIC-059
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [861d5223]
pull_requests: []
labels: [m14, ui, rehearse]
estimate: 1
created: 2026-11-22
updated: 2026-11-22
---

# BUG-0027: The Memory HUD keeps counting after the game is won

## Observed behaviour

Found while auditing STORY-0175 / EPIC-059 (2026-11-22, display :91). After a stopwatch game was won, the win message read "All pairs found in 4:56." while the HUD read "Time 4:59" in the same screen, and "Time 5:29" about 30 s later. Screenshots: `/tmp/claude-0/audit/g1/17-victory.png`, `/tmp/claude-0/audit/g1/18-board-960.png`. The clock message is sent only while the outcome is not set (`crates/studyfrog-ui/src/view/memory/board.rs`), but the HUD keeps reading the live elapsed time.

**Fix (2026-11-22).** A finished game's clock stops at its outcome (`studyfrog-rehearsal/src/memory.rs` `tick_memory_timer`), so the HUD time is the time of the win. Test: `studyfrog-rehearsal/tests/memory.rs` `a_finished_game_keeps_its_time_on_later_ticks`. Running app: the Pair game was won at 0:16 ("All pairs found in 0:16."); 30 s later the HUD still reads 0:16 (`/tmp/claude-0/fix1/0027-won-t30.png`).

Freeze the HUD time at the win time. Reproduction: finish a stopwatch Memory game (Pairs left 0), read the HUD, wait 30 s, read it again. Actual: it keeps rising.

## Expected behaviour

- [x] After the last pair is found, the HUD time stops at the time of the win
- [x] The HUD time and the time in the win message are the same

## Steps to reproduce

Not recorded separately before the move to `docs/planning/`.

## Environment

Not recorded separately before the move to `docs/planning/`.

## Root cause

Not recorded separately before the move to `docs/planning/`. See Notes.

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- None.

### Dependencies

- STORY-0175 / EPIC-059

### Open Questions

- None.
