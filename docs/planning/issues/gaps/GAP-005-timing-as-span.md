---
id: GAP-005
type: gap
title: "Timing emits an event, not a span"
status: resolved
resolution: delivered
priority: low
area: debugging
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-004]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [crate-debugging]
created: 2026-12-03
updated: 2026-12-04
---

# GAP-005: Timing emits an event, not a span

## Current state

`time_it` logs one debug event with the elapsed time. It does not open a span, so the timing does not appear as context for the events inside the operation.

## Desired state

The prompt asks for spans that record how long a named operation took, and emit that as a log event.

## Impact

Events inside a timed operation are not grouped under its name.

## Resolution

Resolved (2026-12-04). `time_it` opens a debug span named `timed` with the operation name as a field, and keeps it entered for the operation. Tested in `crates/debugging/src/timing/tests/mod.rs` with a recording subscriber.
