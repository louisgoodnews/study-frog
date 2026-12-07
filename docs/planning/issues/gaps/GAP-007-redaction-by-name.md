---
id: GAP-007
type: gap
title: "Redaction works by type only, not by field name"
status: resolved
resolution: delivered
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
commits: [1bee03e3, dcac69a4]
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

Delivered. DEC-0025 accepted by the owner on 2026-12-07 (commit 1bee03e3). The field-name list is `LogConfig::redact`; the human sink uses a custom `FormatFields` and the JSON sink a custom event formatter, in `crates/logging/src/redact/`. Verified with `cargo test -p studyfrog-logging` and `-p studyfrog-cli` on Windows (the Linux gate not run). Recent-lines buffer: it stores only the message text, so no named field reaches it; a secret written into a message string is not covered by this item.
