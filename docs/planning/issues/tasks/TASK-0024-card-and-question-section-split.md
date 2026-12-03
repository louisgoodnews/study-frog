---
id: TASK-0024
type: task
title: "Card and question section split"
status: done
resolution: completed
priority: medium
story: STORY-0010
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [2df80399]
pull_requests: []
labels: [m2, md]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0024: Card and question section split

## Description

Spec: docs/specs/markdown-schema.md.

Card and question section split.

## Definition of done

- [x] Body splits on the first line that is exactly `???`
- [x] A `???` inside a code fence does not split
- [x] Missing separator is a typed error

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`sections.rs` + `codeblock.rs` (shared fence tracker). CRLF tolerated. A front with an unclosed fence cannot be rendered (see TASK-0022).

### Dependencies

TASK-0021.
