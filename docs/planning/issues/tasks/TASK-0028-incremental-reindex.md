---
id: TASK-0028
type: task
title: "Incremental reindex"
status: done
resolution: completed
priority: medium
story: STORY-0012
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [d6047d2c]
pull_requests: []
labels: [m2, store, perf]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0028: Incremental reindex

## Description

Reconcile files and index by id and content hash (ADR 0003).

Incremental reindex.

## Definition of done

- [x] Content hash decides re-parse
- [x] Rename keeps history (id-based)
- [x] 10k-note cold scan under the 3 s budget (measured)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

In-house 64-bit hash (`hash.rs`), no crate: it only decides whether a file with a new mtime really changed. Unchanged files are stat-only. Measured (10k notes, in-memory DB, i9-11900K): scan+parse 282 ms, cold index 571 ms, warm reindex 43 ms vs the 3 s budget. Cached prepared statements cut the cold index from ~1.0 s to ~0.55 s.

### Dependencies

TASK-0027.
