---
id: GAP-004
type: gap
title: "Spans and context are not re-exported by the logging crate"
status: resolved
resolution: delivered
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
updated: 2026-12-04
---

# GAP-004: Spans and context are not re-exported by the logging crate

## Current state

The logging crate re-exports the event macros and `Level`. `span!` and the span types are not re-exported, so callers need a direct `tracing` dependency to use spans.

## Desired state

The prompt asks for spans that carry a command ID or a request ID into every event inside them.

## Impact

Projects either add `tracing` next to this crate, or log without context.

## Resolution

Resolved (2026-12-04). `studyfrog_logging` re-exports `span`, `Span` and the level span macros, and provides `request_span` and `command_span`. Tests in `crates/logging/src/context/tests/mod.rs` check that an event inside a request span is inside the request.
