---
id: STORY-0160
type: story
title: "Local FSRS-6 Parameter Optimization Engine"
status: done
resolution: completed
priority: medium
epic: EPIC-054
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, srs]
estimate: 5
created: 2026-11-13
updated: 2026-11-16
---

# STORY-0160: Local FSRS-6 Parameter Optimization Engine

## User story

Implement a local, dependency-free Adam optimizer in Rust that trains personal FSRS-6 weights directly from historical review logs in SQLite.

## Acceptance criteria

- [x] Pure Rust Adam gradient descent optimizes 21 FSRS-6 weights on local SQLite reviews
- [x] L2 regularization penalizes drift from default priors to prevent overfitting
- [x] Settings screen offers 1-click 'Optimize Parameters' button with before/after log-loss metrics

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Personalizing the FSRS-6 spaced repetition scheduler to individual learners.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-054
