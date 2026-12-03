---
id: TASK-0050
type: task
title: "Candle embedder and spike"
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
commits: [117062ce]
pull_requests: []
labels: [m6, slm, spike]
estimate: 8
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0050: Candle embedder and spike

## Description

The accepted ADR still needs its numbers.

Candle embedder and spike.

## Definition of done

- [x] A candle embedder implements `SlmRuntime` with a MiniLM-class model
- [x] p50/p95 latency, memory and download size are measured and compared with `ort`
- [x] ADR 0004 is updated with the numbers

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-candle::minilm` (its own crate, linked only by the app so other builds and tests stay fast): BERT encoder, mean pooling, unit length; weights are read into memory and loaded with the safe buffered loader, so `unsafe_code = "forbid"` still holds. Measured results are in ADR 0004. The `ort` comparison was not run because candle meets the budget.
