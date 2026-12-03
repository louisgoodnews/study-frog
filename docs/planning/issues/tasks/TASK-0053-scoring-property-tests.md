---
id: TASK-0053
type: task
title: "Scoring property tests"
status: done
resolution: completed
priority: medium
story: STORY-0024
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [264ba850]
pull_requests: []
labels: [m6, slm, test]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0053: Scoring property tests

## Description

The spec lists the properties.

Scoring property tests.

## Definition of done

- [x] Range, determinism, identity, empty answer and whitespace independence as properties
- [x] Ordering right > close > wrong on the lexical runtime

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`crates/studyfrog-slm/tests/score.rs`. Thresholds are not calibrated: that needs a labelled set and a semantic model.

### Dependencies

TASK-0052.
