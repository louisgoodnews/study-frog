---
id: EPIC-054
type: epic
title: "FSRS Auto-Tuning and Inline Card Capture"
status: done
resolution: completed
priority: medium
milestone: MS-015
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, srs, md]
created: 2026-11-13
updated: 2026-11-16
---

# EPIC-054: FSRS Auto-Tuning and Inline Card Capture

## Summary

Default FSRS parameters assume average human memory. Power users benefit from personalized model weights, and taking notes in markdown should naturally yield cards without modals.

Provide a local Adam optimizer for FSRS-6 parameter training on SQLite review history and an inline Term :: Definition syntax scanner in markdown notes.

## Acceptance criteria

- [x] Adam gradient descent optimizer personalizes 21 FSRS-6 parameters on local review history
- [x] Log-loss minimization and L2 regularization prevent overfitting on small review sets
- [x] Inline card syntax scanner extracts Term :: Definition pairs from markdown documents
- [x] Virtual item indexing syncs inline cards into SQLite without creating separate files

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

See docs/v0.9.0-roadmap.md.
