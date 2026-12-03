---
id: TASK-0022
type: task
title: "Round-trip property test"
status: done
resolution: completed
priority: medium
story: STORY-0009
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [2df80399]
pull_requests: []
labels: [m2, md, testing]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0022: Round-trip property test

## Description

Guards the never-lose-user-data promise.

Round-trip property test.

## Definition of done

- [x] proptest generates items of every kind; parse(render(x)) == x
- [x] Regression seeds committed

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`tests/roundtrip.rs`: 1000 generated documents of all four kinds; `parse(render(x)) == x`, rendering is stable, parser never panics on arbitrary input. Documents whose front text would swallow the `???` separator are rejected at render time (`AmbiguousSeparator`) instead of corrupting the file.

### Dependencies

TASK-0020, TASK-0021.
