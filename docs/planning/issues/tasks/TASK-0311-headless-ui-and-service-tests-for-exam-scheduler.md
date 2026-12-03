---
id: TASK-0311
type: task
title: "Headless UI, service, and re-balancing tests for the Exam Scheduler"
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

# TASK-0311: Headless UI, service, and re-balancing tests for the Exam Scheduler

## Description

Part of `STORY-0248`. Provides end-to-end automated verification for the Exam Scheduler.

Add service integration tests in `crates/studyfrog-service/tests/` and headless UI tests in `crates/studyfrog-ui/tests/` covering the full exam scheduling and re-balancing workflow.

## Definition of done

- [x] Service integration tests verify creating an exam plan, attaching stacks/items, proposing weeks from stats, generating blocks, and re-balancing after missed days
- [x] Headless `egui_kittest` tests verify the Exam Scheduler UI (Custom vs Proposed toggle, preview rendering, Apply, Calendar/Home visibility, and accessible widget names)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Run with `RUST_MIN_STACK=16777216` and verify `assert_all_named`.

### Dependencies

- `STORY-0248`, `TASK-0310`
