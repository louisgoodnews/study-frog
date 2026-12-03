---
id: STORY-0247
type: story
title: "Adaptive preparation-window estimator and windowed item scheduler"
status: done
resolution: completed
priority: medium
epic: EPIC-076
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 32ff2300]
pull_requests: []
labels: [m14, srs, report, calendar]
estimate: 5
created: 2026-11-26
updated: 2026-11-26
---

# STORY-0247: Adaptive preparation-window estimator and windowed item scheduler

## User story

Implement two pure, deterministic engines in `studyfrog-calendar` / `studyfrog-srs`:
1. **Preparation-Window Estimator**: computes recommended weeks and factor notes from item count, familiarity, FSRS state, lapse/accuracy stats, and daily study budget.
2. **Windowed Item Scheduler & Re-balancer**: distributes associated items across the preparation window, prioritizes weak/new material early, respects daily caps, and re-balances smoothly when plans change.

## Acceptance criteria

- [x] A pure estimator function proposes a preparation window in weeks from linked item count, familiarity, FSRS stability/retrievability, historical accuracy, and daily capacity, returning both the week count and a short explanation of factors
- [x] A pure windowed scheduler distributes linked items across `[exam_date - N weeks, exam_date - 1 day]`, front-loading new and low-familiarity items and pacing spaced reviews toward exam day
- [x] Re-balancing recomputes remaining days cleanly when items are added/removed, the exam date shifts, or planned days are missed
- [x] Deterministic unit and property tests verify schedule coverage, date bounds, and re-balancing behavior

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The core value of the Exam Scheduler (`EPIC-076`) is turning a target exam date and a set of study items into a realistic, evidence-based study plan—either for a week window chosen by the user or one proposed by StudyFrog from the learner's own stats.

### Design Notes

- Reuse existing `studyfrog-srs` and `studyfrog-report` familiarity/velocity metrics; inject clocks/dates as arguments (P2) so all scheduling math is 100% deterministic.

### Dependencies

- `EPIC-076`, `STORY-0246`
- Child tasks: `TASK-0307`, `TASK-0308`
