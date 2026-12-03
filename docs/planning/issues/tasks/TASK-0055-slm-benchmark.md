---
id: TASK-0055
type: task
title: "SLM benchmark"
status: done
resolution: completed
priority: medium
story: STORY-0025
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [264ba850]
pull_requests: []
labels: [m6, bench]
estimate: 1
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0055: SLM benchmark

## Description

ADR 0004 sets a budget of p95 under 150 ms.

SLM benchmark.

## Definition of done

- [x] A benchmark of comparing a 30-word answer
- [x] The result is recorded

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`crates/studyfrog-slm/benches/compare.rs`: about 21 microseconds per comparison (lexical runtime, this machine). The semantic runtime must be measured the same way.

### Dependencies

TASK-0052.
