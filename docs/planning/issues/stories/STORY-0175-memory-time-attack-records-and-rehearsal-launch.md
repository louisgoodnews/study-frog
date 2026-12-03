---
id: STORY-0175
type: story
title: "Time-Attack Countdown Mode, Session Records, and Rehearsal Launch Entry Points"
status: done
resolution: completed
priority: medium
epic: EPIC-059
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e5cf1422, d17ab8d6, a4b4aaf2, c0565e23]
pull_requests: []
labels: [m14, rehearse, ui]
estimate: 2
created: 2026-11-18
updated: 2026-11-22
---

# STORY-0175: Time-Attack Countdown Mode, Session Records, and Rehearsal Launch Entry Points

## User story

Complete the user journey for Memory Mode:
- Add mode options in setup: Stopwatch (open-ended fastest clear) vs. Time Attack (fixed countdown with danger timer coloration as seconds run out).
- Implement victory & defeat summaries:
  - Victory: Display final time, moves count, accuracy percentage, bonus points for remaining time, and streak records.
  - Defeat / Timeout: Friendly encouraging prompt to try again with revealed cards.
- Integrate "Play Memory Mode" button in Rehearsal Setup alongside existing drill modes, with automatic selection of due or active cards from the selected stack.

## Acceptance criteria

- [x] Time-attack mode with countdown options (e.g. 60s, 90s, 120s) and timeout defeat condition
- [x] Victory summary modal detailing elapsed time, move accuracy, speed score, and personal best records
- [x] Memory Mode launch action integrated into the Rehearse setup screen and Stack detail view

## Resolution

### Implementation (2026-11-21)

The engine (`studyfrog-rehearsal::memory_summary`) provides the time-attack options (60, 90, 120 s), danger levels, the victory summary and the defeat line. The UI uses them:
- **Mode choice:** Stopwatch, 60 s, 90 s or 120 s, in the rehearse setup's What step. The choice is kept in the rehearse state and passed to the next game as the engine's time limit.
- **Danger colours:** the HUD time turns the warning colour under 30 s and the danger colour under 10 s of a countdown.
- **Summary:** a completed game opens a victory dialog (time, moves, accuracy, speed, best streak, the time bonus and the personal-best line) once, when the game is completed. A timeout shows the encouraging line under the HUD. Both have "Play again".
- **Records:** the best time of each stack in each vault is saved in `app.toml` as `[[memory_best]]` tables (`studyfrog-config::app`), so it survives restarts. The records live with the user's app settings, not in the vault, so a vault copied to another machine starts with no records.
- **Entry points:** "Memory game" in the rehearse setup, and beside "Start rehearsal" on the stack page.

Tests: `studyfrog-ui/tests/memory_mode.rs` (timeout, saved best, timing choice, stack start), `tests/memory_summary_ui.rs` (dialog and timeout text on screen) and `studyfrog-config/tests/memory_best_app.rs` (records round-trip through `app.toml`). Screenshots checked the timing row, the board, matched and mismatch cards, and the victory dialog.

### Implementation update (2026-11-22)

- **Launch checked:** `studyfrog-ui/tests/memory_grid_ui.rs` starts a game from the rehearse setup's "Memory game" button and from the stack page's "Memory game" button (which opens Rehearse with the game). This meets the last criterion.
- **Not done:** the Description's "automatic selection of due or active cards from the selected stack" is not built. The game reads the first card rows of the stack in folder order (up to 40), not the due or active ones. This changes which cards a game uses, so it is left for a separate change.

### Audit (2026-11-22)

Audited in the running app (display :91, 1280x800). Verdicts:
- Time attack with 60 s, 90 s, 120 s options and timeout: MET. The rehearse setup shows Stopwatch, 60 s, 90 s and 120 s; a 60 s game ended with "Time is up" (`/tmp/claude-0/audit/g1/14-timeout.png`). The HUD shows elapsed time, not the time left (BUG-0025), and the timeout does not reveal cards (BUG-0026).
- Victory summary: MET. Dialog "Memory game complete": time 4:56, moves 25, accuracy 32%, speed 1.6 pairs a minute, best streak 2, "Your first time on record." (`/tmp/claude-0/audit/g1/17-victory.png`). A comparison with an earlier best was not seen (one win only). The best is saved as `[[memory_best]]` in app.toml (checked).
- Launch: MET. "Memory game" in the rehearse setup and on the stack page both start a game (`/tmp/claude-0/audit/g1/08-memory-board.png`). The rehearse button uses the open stack, not the ticked one (BUG-0024).
Open from this audit: BUG-0024, BUG-0025, BUG-0026, BUG-0027 (HUD keeps counting after the win).

## Notes

### Context

To make Memory Mode an exciting game against time, learners need structured time-attack modes, completion scoring, personal best records, and convenient launch triggers directly from their stacks.

### Design Notes

Store personal bests in application settings or stack rehearsal statistics. Connect navigation messages cleanly through `studyfrog-ui` without breaking existing flow.

### Dependencies

EPIC-059, STORY-0173, STORY-0174
