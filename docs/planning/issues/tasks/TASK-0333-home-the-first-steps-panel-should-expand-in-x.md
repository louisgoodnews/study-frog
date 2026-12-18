---
id: TASK-0333
type: task
title: "Home: the 'first steps' panel should expand in X"
status: dropped
resolution: wont-do
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [47682c2f]
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-17
---

# TASK-0333: Home: the 'first steps' panel should expand in X

## Description

On Home, the 'New here? Take the first steps' panel should expand in the X direction to the full width of its row.

Area: `crates/studyfrog-ui/src/view/home*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [ ] Code implemented
- [ ] Unit and integration tests added or updated where the layout is testable
- [ ] `scripts/check.sh` passes
- [ ] Screenshots checked at narrow and desktop widths

## Notes

- Research: docs/research/ui-layout-open-problems.md#task-0333

## Resolution

Closed as won't do by the owner (2026-12-17). The indent fix is merged (commit 47682c2f, merge a47b759b): the tour sentence starts under the title. The screenshots were taken at the wrong window sizes, so the 1600 px check is not on record. No further work is planned under this item.
