---
id: GAP-007
type: gap
title: "Redaction works by type only, not by field name"
status: open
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
updated: 2026-12-03
---

# GAP-007: Redaction works by type only, not by field name

## Current state

`Redacted<T>` hides a value only when the caller wraps it. A plain value logged under a sensitive name, such as `token`, is written in full.

## Desired state

The prompt asks that sensitive fields are redacted before they reach any sink.

## Impact

A forgotten wrapper leaks a secret into the logs.

## Resolution

Open. A field-name list in `LogConfig` would need a layer that inspects field values, which is a larger design. Record a decision before building it.
