---
id: TASK-0324
type: task
title: "Items: the 'No items here yet' panel should fill the space and centre its text"
status: done
resolution: completed
resolution: completed
priority: low
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0323]
duplicate_of: null
references: [crates/studyfrog-ui/src/view/library_table.rs]
commits: [298d784, b42c7ea]
pull_requests: []
labels: [ui, items]
created: 2026-12-04
updated: 2026-12-14
---

# TASK-0324: Items: the 'No items here yet' panel should fill the space and centre its text

## Description

In the Items view, the empty state in `draw` (`crates/studyfrog-ui/src/view/library_table.rs`) is a bare label
at the top left. It should be a panel that covers all the available space in both the X and Y directions, with
its text centred horizontally and vertically. This applies to both messages: "No items here yet." and
"No items match. Clear the search?".

Allocate the available rectangle (for example with `ui.allocate_ui_with_layout` and the full available size),
then lay the label out centred in both axes.

## Definition of done

- [ ] Code implemented in `view/library_table.rs`
- [ ] Unit and integration tests added or updated where the layout is testable
- [ ] `scripts/check.sh` passes
- [ ] Docs updated if behaviour changed

## Resolution

When closed: what was delivered, with links to commits or PRs. When dropped: why.

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0324

Same kind of layout fix as TASK-0323 (Folders status panel). Verify with a screenshot of the Items view when
the list is empty, at narrow and desktop widths.
