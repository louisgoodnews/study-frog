---
id: TASK-0029
type: task
title: "File watcher"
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
labels: [m2, store]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0029: File watcher

## Description

Keeps the index fresh while the app runs.

File watcher.

## Definition of done

- [x] Create/modify/delete/rename events update the index
- [x] Burst of events coalesced

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

**Decision (P10): polling, no watcher dependency.** A stat-only poll of 10k files costs ~43 ms, bursts coalesce by construction, files modified within a settle window are deferred so half-written files are not indexed, and the clock is injected. inotify (via the `inotify` crate; our own code is `unsafe`-free) remains an option if a profile ever shows polling matters. `notify` was rejected: cross-platform weight we do not need.

### Dependencies

TASK-0028.
