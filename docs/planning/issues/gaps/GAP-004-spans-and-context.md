---
id: GAP-004
type: gap
title: "Spans and context are not re-exported by the logging crate"
status: open
resolution: null
priority: medium
area: logging
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-005]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [crate-logging]
created: 2026-12-03
updated: 2026-12-03
---

# GAP-004: Spans and context are not re-exported by the logging crate

## Current state

The logging crate re-exports the event macros and `Level`. `span!` and the span types are not re-exported, so callers need a direct `tracing` dependency to use spans.

## Desired state

The prompt asks for spans that carry a command ID or a request ID into every event inside them.

## Impact

Projects either add `tracing` next to this crate, or log without context.

## Resolution

Open. Re-export the span macros and add a helper for a context span, with a test that an event inside it carries the field.
