---
id: TASK-0185
type: task
title: "New items default to the highest difficulty and medium priority"
status: done
resolution: completed
priority: medium
story: STORY-0071
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [637b4e1e]
pull_requests: []
labels: [m10, ui]
estimate: 1
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0185: New items default to the highest difficulty and medium priority

## Description

The owner asked on 2026-11-02 (during the 0.3.0 work) to make the Create dialog easier to use, closer to Jira's Create dialog, and to give new items defaults.

Cards, notes and questions made in the Create dialog, by import or by the card form write `priority: medium` and `difficulty: difficult` unless the user gave them.

## Definition of done

- [x] An item created without a priority or difficulty gets priority medium and difficulty difficult, written to its file
- [x] A priority or difficulty the user chose is kept

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.
