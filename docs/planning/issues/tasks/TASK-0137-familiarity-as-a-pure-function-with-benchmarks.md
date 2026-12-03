---
id: TASK-0137
type: task
title: "Familiarity as a pure function with benchmarks"
status: done
resolution: completed
priority: medium
story: STORY-0058
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [844ae783, eb79d041]
pull_requests: []
labels: [m10, srs, report]
estimate: 5
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0137: Familiarity as a pure function with benchmarks

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Implement the formula from the spec in the report crate with property tests, a benchmark and the validation numbers.

## Definition of done

- [x] A pure function returns the value in 0.0 to 1.0 and its confidence from the history, and a stack's value from its items
- [x] Properties hold: a view never lowers it, an easier rating raises it more than a harder one, a harder rating lowers it, a shorter view never gives a lower value than a longer one, and without contact the value never rises and falls only while the item is not Complete and its exam date has not passed
- [x] 10k items are valued within the budget in the spec, measured with a benchmark
- [x] Error on the simulated history is recorded in docs/specs/reports.md

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Done in `studyfrog_report::familiarity` with the constants of the specification in `FamParams` (`gap_factor`, off by default, is an experiment that is not in the specification). The validation numbers are in `docs/specs/reports.md`: on the simulated history the value separates nothing at the due date (AUC 0.51, expected because FSRS equalises recall there) and ranks items by true readiness with a Spearman correlation of 0.38.

Updated 2026-11-02 at the owner's request: the exam or due date also damps gains close to it (`FamParams.exam_ramp`, 14 days and a floor of 0.5), and the answer speed is stored with each review and used in scheduling.

### Dependencies

The specification task of this story.
