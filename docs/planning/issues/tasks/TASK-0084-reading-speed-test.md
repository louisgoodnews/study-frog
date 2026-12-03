---
id: TASK-0084
type: task
title: "Reading-speed test"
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
commits: [aebcb0b4]
pull_requests: []
labels: [m6, rehearsal, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0084: Reading-speed test

## Description

The 238 wpm average is a guess about the user; measuring it makes fast and slow reads meaningful.

Reading-speed test.

## Definition of done

- [x] Settings has a test: read lorem ipsum text, press done, get words per minute
- [x] The result is kept in app.toml as `reading_wpm` (50 to 1000) and can be reset to the default
- [x] Runs and the review use the measured speed as the baseline

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`ui::reading_test` (pure; time from `State::now`), `rehearsal::reading::measured_wpm` and `reading_params`, `config::app`. Lorem ipsum is Latin-looking, so it reads a little slower than real prose; the speed is a baseline for comparison, not a benchmark. A run keeps the speed it started with.

### Dependencies

TASK-0082.
