---
id: GAP-005
type: gap
title: "Timing emits an event, not a span"
status: open
resolution: null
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
updated: 2026-12-03
---

# GAP-005: Timing emits an event, not a span

## Current state

`time_it` logs one debug event with the elapsed time. It does not open a span, so the timing does not appear as context for the events inside the operation.

## Desired state

The prompt asks for spans that record how long a named operation took, and emit that as a log event.

## Impact

Events inside a timed operation are not grouped under its name.

## Resolution

Open. Open a span inside `time_it` once GAP-004 provides the span types.
