---
id: TASK-0033
type: task
title: "Persist run events"
status: done
resolution: completed
priority: medium
story: STORY-0014
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [1bd66a45]
pull_requests: []
labels: [m3, store, rehearsal]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0033: Persist run events

## Description

Schema exists (storage-schema.md).

Persist run events.

## Definition of done

- [x] Append-only run_event rows, one transaction per item
- [x] Run, queue and state persisted; a run left Running is recovered as Aborted on start
- [x] Reviews and mem_state updated from ratings

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Store: `runs.rs` (run, queue, append-only events with payloads, crash recovery that closes the log with `run_aborted`) and `schedule.rs` (reviews, FSRS memory state). Orchestration lives in the new `studyfrog-service` crate (ADR 0006): `record_step` persists events and, for `UpdateSchedule` plans only, writes a review and new memory state per rating, all in one transaction. SM-2 is not wired into the service yet (FSRS only).

### Dependencies

TASK-0031, TASK-0016.

### Open Questions

Resolved: a new application-service crate (ADR 0006, Proposed, flagged for owner review).
