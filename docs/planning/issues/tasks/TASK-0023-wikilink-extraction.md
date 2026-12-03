---
id: TASK-0023
type: task
title: "Wikilink extraction"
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
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0023: Wikilink extraction

## Description

Single pass over the body; borrow slices (no allocation per link where possible).

Wikilink extraction.

## Definition of done

- [x] `[[Title]]`, `[[Title|label]]`, `[[Title#Heading]]` extracted
- [x] Links inside code spans and fences are ignored

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Own scanner (`links.rs`): single pass, borrows from the input, handles code spans of any tick length, fenced blocks (``` and ~~~), backslash escapes; `[[Target#Heading|label]]` combination also supported; links with an empty target (e.g. `[[#Heading]]`) are ignored. pulldown-cmark is not needed for this, so no micro-benchmark was required.

### Dependencies

TASK-0021.
