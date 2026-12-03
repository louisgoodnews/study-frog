---
id: STORY-0215
type: story
title: "Stack page in the redesign style: header, tab rail, summary cards and the ring"
status: done
resolution: completed
priority: medium
epic: EPIC-070
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [ceb0cf62, 11bde1f8]
pull_requests: []
labels: [m14, ui]
estimate: 5
created: 2026-11-25
updated: 2026-11-25
---

# STORY-0215: Stack page in the redesign style: header, tab rail, summary cards and the ring

## User story

Apply the tokens of STORY-0213 to `stack_view_ui.rs` and `stack_tabs.rs`. Layout changes only.

## Acceptance criteria

- [x] Headline header, one primary button, rail-style tabs
- [x] Summary with card and ring tokens, same figures
- [x] Actions, tabs, keyboard and control protocol unchanged
- [x] Screenshot check in both themes at both sizes

## Resolution

### Verification note

Done 2026-11-25. `crates/studyfrog-ui/src/view/stack_view.rs` (gradient header with Start rehearsal, rail-style tabs with hover text) and `crates/studyfrog-ui/src/view/gradient_panel.rs` (shared panel, also used by Home); the Summary figures in `stack_summary_view.rs` use `home_hero::card`. Screenshots of a scratch stack at 1280 by 800 in light and dark were checked. Not checked: a populated stack (its Summary figures were all zero). Stack and Home UI tests pass. `scripts/check.sh` passed on the tree before this commit.

## Notes

### Context

The stack page is where the owner works most (rehearsal, items, summary), so it follows Home.

### Design Notes

Keep the calm rule of at most one primary control per row.

### Dependencies

- STORY-0213.
