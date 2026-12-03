---
id: TASK-0082
type: task
title: "Reading-speed rating suggestion"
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
commits: [32143c91]
pull_requests: []
labels: [m6, rehearsal]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0082: Reading-speed rating suggestion

## Description

A fast read means either known well (easy) or not read because it means nothing yet (hard).

Reading-speed rating suggestion.

## Definition of done

- [x] Reading time is the time between reveal and rating, paused time excluded
- [x] Baseline 238 words per minute; faster than 75 % of the expected time counts as fast; backs under 8 words are ignored
- [x] A known item rated Good becomes Easy; a new item rated Good or Easy becomes Hard; low ratings are never overridden

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-rehearsal::reading`, pure and property-tested. Whether the item is new comes from its review history before the run. Words are counted by whitespace, so scripts without spaces are not measured well. The constants are defaults in code, not yet settings.
