---
id: TASK-0310
type: task
title: "Surface exam-scheduled blocks in Calendar, Home, and one-click scoped Rehearsal"
status: done
resolution: completed
priority: medium
story: STORY-0248
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 32ff2300]
pull_requests: []
labels: [m14, calendar, ui]
estimate: 2
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0310: Surface exam-scheduled blocks in Calendar, Home, and one-click scoped Rehearsal

## Description

Part of `STORY-0248`. Makes generated exam schedules actionable right from the daily views users already visit.

Integrate persisted `ExamScheduleBlock` rows into Calendar views, Home summaries, and Rehearsal launch in `studyfrog-service` and `studyfrog-ui`.

## Definition of done

- [x] Scheduled exam study blocks appear in Calendar (Month, Week, Day views) and Home (`Coming up` / `Due now`) with the exam title and item count
- [x] Clicking a scheduled exam block offers a one-click `"Rehearse exam items"` action that starts a rehearsal run scoped to that day's scheduled item set
- [x] Completing scheduled reviews updates remaining exam block progress cleanly

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Reuse existing `studyfrog-calendar` entry rendering and `Msg::Home` / `Msg::Rehearse` launch paths.

### Dependencies

- `STORY-0248`, `TASK-0309`
