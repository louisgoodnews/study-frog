---
id: EPIC-005
type: epic
title: "Markdown and front-matter"
status: done
resolution: completed
priority: medium
milestone: MS-002
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m2, md]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-005: Markdown and front-matter

## Summary

Markdown is the source of truth for content (ADR 0003, 0005).

Parsing and rendering in `studyfrog-md`, pure functions over text.

## Acceptance criteria

- [x] Every item kind parses from and renders to Markdown with front-matter
- [x] `parse(render(x)) == x` holds; unknown keys preserved
- [x] Bad files produce typed errors with file and line, never panics

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0009, STORY-0010.

### Dependencies

M1 exit.

### Open Questions

Which CommonMark crate if GFM tables are needed in previews (pulldown-cmark first, per ADR 0005)?
