---
id: BUG-0024
type: bug
title: "The Memory game button in the rehearse setup ignores the stacks ticked in the What step"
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
estimate: 2
created: 2026-11-22
updated: 2026-11-22
---

# BUG-0024: The Memory game button in the rehearse setup ignores the stacks ticked in the What step

## Observed behaviour

Found while auditing STORY-0175 / EPIC-059 in the running app (2026-11-22, display :91). The Memory game button in the rehearse setup plays the stack open in the library, not the stacks ticked under Stacks. Reproduced: Bio ticked, Geo (one card) open in Items, Memory game shows "This stack needs at least two cards to play." Screenshots: `/tmp/claude-0/audit/g1/04-after-close.png` (Bio ticked, 60 s selected), `/tmp/claude-0/audit/g1/03-memory-setup.png` (the error). Code: `crates/studyfrog-ui/src/setup/memory.rs` `fn start` reads `state.browser.selection`, not the rehearse state's ticked stacks.

**Fix (2026-11-22).** The Memory game button in the setup starts from the ticked stack (`setup/stack_source.rs`, `setup/memory.rs`); the stack page's button still plays its own stack, and Play again replays the game's stack. The too-few-cards message names the stack (`setup/memory_deck.rs`). Tests: `studyfrog-ui/tests/memory_mode.rs` `the_memory_game_plays_the_stack_ticked_in_the_setup`, `the_stack_page_game_still_plays_its_own_stack_over_a_ticked_one`, `too_few_cards_names_the_stack_that_was_played`, `play_again_replays_the_same_stack_not_the_current_pick`. Running app: Bio ticked while Geo (one card) is open, the game is Bio's 16 tiles (`/tmp/claude-0/fix1/0024-memory-start.png`, `/tmp/claude-0/fix1/0025-hud-after-7s.png`).

Make the rehearse setup's Memory game button use the ticked stack, or hide the stack checkboxes for it and say which stack it uses. Keep the stack-page button as it is.

Reproduction: 1) Open Rehearse. 2) Tick Bio under Stacks. 3) In Items, open Geo (one card). 4) Back in Rehearse, click Memory game. Actual: the error above. Expected: the game plays Bio.

## Expected behaviour

- [x] With a stack ticked in the rehearse setup What step, Memory game plays that stack even when another stack is open in the library
- [x] The Memory game button shows an error only when the ticked stack has fewer than two usable cards, and names that stack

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
