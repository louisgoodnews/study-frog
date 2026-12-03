---
id: TASK-0101
type: task
title: "Home page"
status: done
resolution: completed
priority: medium
story: STORY-0038
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [bcbed82a]
pull_requests: []
labels: [m8, ui]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0101: Home page

## Description

The owner asked for a consistent look, a home page, a clearer library and a better rehearsal screen.

Home page.

## Definition of done

- [x] The summary counts ready, due and new items for today, the streak, reviews today, stacks waiting, planned sessions and recent items and runs
- [x] Start today's rehearsal and Rehearse per stack begin a run or open its setup
- [x] A vault opens on the home page

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`service::home`, `store::home`, `home_ui.rs`, `view/home.rs`. The summary reloads when the home or library screen is opened.
