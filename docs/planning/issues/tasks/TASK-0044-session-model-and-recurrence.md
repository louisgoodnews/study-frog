---
id: TASK-0044
type: task
title: "Session model and recurrence"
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
labels: [m5, calendar, core]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0044: Session model and recurrence

## Description

Hinnant civil-date algorithms, already used by the RFC 3339 codec.

Session model and recurrence.

## Definition of done

- [x] Civil dates (weekday, month grid, day arithmetic) shared by core, md and calendar
- [x] `Session` data with recurrence (none, daily, weekly weekdays, monthly), optional end date or count, cancelled dates
- [x] `occurrences(session, from, to)` is pure, sorted, bounded and property-tested
- [x] Monthly on the 31st skips months without one

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Civil-date arithmetic now lives in `core::civil` (Date, Weekday, month grid, add_days/add_months, local<->UTC with a caller-supplied offset, ISO date/time text) and `md`'s RFC 3339 codec uses it (one copy). `studyfrog-calendar`: `Session` (repeat never/daily/weekly on weekdays/monthly, ends forever/on/after N, cancelled dates), `occurrences` and `occurrences_all`, `validate_session`. Expansion is checked against a naive day-by-day oracle on 400 random cases, plus the 31st-of-the-month, every-other-week and far-future cases. `After(n)` is capped at 10,000.
