---
id: TASK-0062
type: task
title: "Report screens and benchmark"
status: done
resolution: completed
priority: medium
story: STORY-0029
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [d9b41033]
pull_requests: []
labels: [m7, ui, bench]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0062: Report screens and benchmark

## Description

Report screens and benchmark.

## Definition of done

- [x] A Reports screen with retention, time to answer and reviews ahead; every bar also shows its numbers as text
- [x] A benchmark on about 100,000 reviews, each report under 50 ms

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`ui::view::reports`, `service::reports`, `report/benches/reports.rs`: 0.38 ms, 1.3 ms and 6.6 ms for 103,596 reviews.

### Dependencies

TASK-0061.
