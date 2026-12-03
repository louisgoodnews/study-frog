---
id: TASK-0049
type: task
title: "SlmRuntime trait"
status: done
resolution: completed
priority: medium
story: STORY-0023
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [264ba850]
pull_requests: []
labels: [m6, slm]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0049: SlmRuntime trait

## Description

The runtime must be replaceable.

SlmRuntime trait.

## Definition of done

- [x] `SlmRuntime::embed` returning one vector per text
- [x] `SlmError` with Display, distinguishing an unavailable model from a failure

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-slm::runtime`. A hand-made table runtime in the scoring tests proves a second implementation drives the same scoring.
