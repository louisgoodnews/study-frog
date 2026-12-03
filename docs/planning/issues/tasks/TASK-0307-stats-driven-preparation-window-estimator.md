---
id: TASK-0307
type: task
title: "Stats-driven preparation-window estimator (propose_prep_weeks)"
status: done
resolution: completed
priority: medium
story: STORY-0247
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 32ff2300]
pull_requests: []
labels: [m14, srs, report]
estimate: 3
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0307: Stats-driven preparation-window estimator (propose_prep_weeks)

## Description

Part of `STORY-0247`. Enables StudyFrog to propose an evidence-based preparation window in weeks rather than forcing the student to guess.

Implement `propose_prep_weeks` as a pure function combining item count, familiarity, FSRS stability/difficulty, recent accuracy, and daily budget into a recommended week count plus a concise list of human-readable reasons.

## Definition of done

- [x] A pure free function `propose_prep_weeks` computes a recommended week interval from item count, unstudied share, average familiarity, FSRS stability/lapse stats, and daily study capacity
- [x] Returns both the proposed week count (clamped to available time before `exam_date`) and human-readable factor explanations
- [x] Unit and property tests verify monotonic behavior (more items or lower familiarity never proposes fewer weeks) and edge cases (0 items, exam tomorrow)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Deterministic with injected `today` date (P2); zero randomness.

### Dependencies

- `STORY-0247`, `TASK-0305`
