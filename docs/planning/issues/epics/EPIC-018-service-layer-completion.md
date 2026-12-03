---
id: EPIC-018
type: epic
title: "Service layer completion"
status: done
resolution: completed
priority: medium
milestone: MS-003
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m3, service, store]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-018: Service layer completion

## Summary

Follow-up to M3: gaps left in studyfrog-service after the first end-to-end version (see STATUS.md).

Closes the three gaps (SM-2, budgets from stack limits, filter persistence) plus the stack settings they share.

## Acceptance criteria

- [x] SM-2 is a working per-stack alternative to FSRS in the service
- [x] Daily new/review limits of each stack are honoured by spaced runs
- [x] A run's item filter is persisted with it
- [x] Stack settings are available from the index without parsing files

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0034.

### Dependencies

M3 exit.
