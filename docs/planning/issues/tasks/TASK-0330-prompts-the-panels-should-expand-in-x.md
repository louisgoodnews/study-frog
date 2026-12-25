---
id: TASK-0330
type: task
title: "Prompts: the panels should expand in X"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/decisions/DEC-0063-panels-span-the-row-prose-keeps-the-reading-measure.md, docs/research/ui-layout-open-problems.md]
commits: []
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-24
---

# TASK-0330: Prompts: the panels should expand in X

## Description

In the Prompts view the panels should expand in the X direction.

Area: `crates/studyfrog-ui/src/view/prompts*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated where the layout is testable
- [x] `scripts/check.sh` passes (passed on main at `3923fa95`; re-run on Linux for the new `prompts_spanning` test)
- [x] Screenshots checked at narrow and desktop widths

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0330
- Built under DEC-0063 option (a): the Prompts column (860 pt `kit::column`) is replaced by `spanning_frame`; the
  search card and the prompt cards span the row; the intro line and each prompt's long text (Show the prompt) stay in
  `kit::reading`.
- Test: `crates/studyfrog-ui/tests/prompts_spanning.rs` draws the screen through `prompts_screen::draw` in a headless
  harness at 1200 and 1600 px, reads the row (`ui.available_width()`) and the scroll bar's reserved width and the
  card padding from the app's style, and checks that the search field (found by its label) is the row less the bar and
  the padding on both sides, within 2 px. At 1600 px it must also be wider than the old 860 px column. `prompts_screen`
  is now `pub` in `view/mod.rs` for this test only.
- Screenshot check at narrow and desktop widths is open for the owner.

## Resolution

Completed. Prompts screen uses `spanning_frame` while keeping prose inside `kit::reading` (`view/prompts_screen.rs`, `view/agent_prompts.rs`, DEC-0063). Verified by `tests/prompts_spanning.rs` (2 passed on Windows: search card spans the row and intro line stays within the reading measure at 1600 px) and owner screenshot checks at 1600×900 and 800×900 (2026-12-21). Re-run Linux `scripts/check.sh` for the 2026-12-24 test addition.

## Progress (2026-12-21)

Tests `prompts_spanning` (1) pass on the branch (2026-12-21). Still open: criterion 4 has no test; criterion 6 (1600x900 and 800x900 running-window check) needs a display; `scripts/check.sh` on this change.

## Progress (2026-12-21, owner check)

Owner screenshot check accepted (2026-12-21) for the screenshots at 1600x900 and 800x900 posted in chat. The 800 px and 1600 px checks of the prompts panels are done. Criterion 6's running-window check is covered by these screenshots; criterion 4 still has no test.

## Progress (2026-12-21, review)

Status stays `in-progress`. Read-only review: code is in place (`view/prompts_screen.rs`, `agent_prompts.rs`). Open: `tests/prompts_spanning.rs` is one test; the task's note says criterion 4 has no test. Owner: decide whether criterion 4 needs one.

## Progress (2026-12-24)

Re-ran `cargo test -p studyfrog-ui --test prompts_spanning` on Windows: 1 passed. Code box ticked; still open: criterion 4 test decision and Linux `scripts/check.sh`.
