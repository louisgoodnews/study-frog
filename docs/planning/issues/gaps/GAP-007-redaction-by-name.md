---
id: GAP-007
type: gap
title: "Redaction works by type only, not by field name"
status: planned
resolution: null
priority: medium
area: logging
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-006]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [crate-logging]
created: 2026-12-03
updated: 2026-12-07
---

# GAP-007: Redaction works by type only, not by field name

## Current state

`Redacted<T>` hides a value only when the caller wraps it. A plain value logged under a sensitive name, such as `token`, is written in full.

## Desired state

The prompt asks that sensitive fields are redacted before they reach any sink.

## Impact

A forgotten wrapper leaks a secret into the logs.

## Resolution

Open. The options are recorded in DEC-0025 (proposed, 2026-12-04): a field-name list in `LogConfig`, applied by a custom field formatter in each sink. Nothing is built; the decision needs owner acceptance first.
