---
id: TASK-0179
type: task
title: "Specify the rehearsal modes"
status: done
resolution: completed
priority: medium
story: STORY-0070
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [004c928f]
pull_requests: []
labels: [m10, docs, decision]
estimate: 2
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0179: Specify the rehearsal modes

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Extend the rehearsal run spec before building.

## Definition of done

- [x] docs/specs/rehearsal-run.md describes the modes, what happens at zero, the pause rule, the warnings and the stored fields
- [x] The behaviour at the end of a countdown (the open item counts as not answered, with no rating) is written down

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Written 2026-11-02 in `docs/specs/rehearsal-run.md` (section 'Pacing'). The open item at the end of a countdown counts as not answered, as the owner decided. Proposals not yet confirmed: the 1 to 180 minute limits, no extension of a running countdown, warnings at 60 and 10 seconds.
