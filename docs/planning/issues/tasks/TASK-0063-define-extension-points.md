---
id: TASK-0063
type: task
title: "Define extension points"
status: done
resolution: completed
priority: medium
story: STORY-0030
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [97fb109b]
pull_requests: []
labels: [m8, ext]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0063: Define extension points

## Description

Define extension points.

## Definition of done

- [x] `Importer` (text of a file to cards) and `CardType` (source text to cards) records in the dependency-free crate `studyfrog-ext`
- [x] Contracts documented: pure functions, errors as messages, the application validates and writes the cards

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-ext::types`; docs/EXTENDING.md; ADR 0008 (Proposed).
