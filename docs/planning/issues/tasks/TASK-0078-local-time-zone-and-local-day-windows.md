---
id: TASK-0078
type: task
title: "Local time zone and local-day windows"
status: done
resolution: completed
priority: medium
story: STORY-0020
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a837d4d1]
pull_requests: []
labels: [m5, service, core]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0078: Local time zone and local-day windows

## Description

Fixes the 'UTC day' limitation flagged in STATUS.md.

Local time zone and local-day windows.

## Definition of done

- [x] An offset provider turns UTC instants into local civil date-times and back
- [x] Daily limits and the 'today' of queue building use the local day, not the UTC day
- [x] The provider is the only place that reads the system time zone

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-service::timezone`: `local_offset_minutes` (chrono, clock feature, the only chrono use), `day_window_at(now, offset_fn)` (pure, handles clock changes by refining the offset at midnight) and `local_day_window`. Run previews, run creation and daily limits now use the local day. Tested with a simulated spring-forward (a 23-hour day, consecutive days tile).

### Dependencies

TASK-0044.

### Open Questions

A midnight that does not exist resolves to the first instant after the gap; an ambiguous one to the earlier instant.
