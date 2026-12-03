---
id: TASK-0090
type: task
title: "Reading thresholds in app.toml"
status: done
resolution: completed
priority: medium
story: STORY-0035
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [502e0b13]
pull_requests: []
labels: [m6, followup]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0090: Reading thresholds in app.toml

## Description

An open flag from STATUS.md.

Reading thresholds in app.toml.

## Definition of done

- [x] reading_fast_percent, reading_slow_percent and reading_min_words with ranges and line-numbered errors
- [x] The Settings screen shows the values in force

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`ReadingTuning` in core; `reading_params(wpm, tuning)`.
