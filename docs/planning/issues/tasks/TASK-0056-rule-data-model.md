---
id: TASK-0056
type: task
title: "Rule data model"
status: done
resolution: completed
priority: medium
story: STORY-0026
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a637a6a1]
pull_requests: []
labels: [m7, achieve]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0056: Rule data model

## Description

Rules as data.

Rule data model.

## Definition of done

- [x] `Rule`, `Metric` (runs finished, items rated, easy ratings, items learned, items mastered, streak days), `AchievementScope`
- [x] `achievements.toml` is parsed with line-numbered errors; unknown keys, bad metrics, repeated ids and thresholds of 0 are refused
- [x] A built-in set exists: first run, 10 runs, 7 and 30 day streaks, 20 Easy ratings, 100 mastered, and two per-stack goals

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`core::achievement` (types), `config::achievements` (TOML), `achieve::defaults`. Mastered means scheduled 21 days or more ahead (FSRS stability or SM-2 interval). Only schedule-updating runs write reviews, so practice runs do not count towards review-based achievements.
