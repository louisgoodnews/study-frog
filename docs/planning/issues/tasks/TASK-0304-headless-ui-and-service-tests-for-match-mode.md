---
id: TASK-0304
type: task
title: "Headless UI and service tests for vault-sourced Match mode"
status: done
resolution: completed
priority: medium
story: STORY-0245
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [76cd0f20, 68405e1e]
pull_requests: []
labels: [m14, ui, service]
estimate: 1
created: 2026-11-26
updated: 2026-11-26
---

# TASK-0304: Headless UI and service tests for vault-sourced Match mode

## Description

Part of `STORY-0245`. Ensures vault-sourced Match mode cannot regress back to hardcoded demo cards.

Add unit/integration tests in `crates/studyfrog-service/tests/` and `crates/studyfrog-ui/tests/` covering pair extraction, scope filtering, empty state, and interactive tile matching.

## Definition of done

- [x] Service tests verify Card and Question pair extraction, Markdown stripping, stack filtering, and fresh-round sampling
- [x] Headless `egui_kittest` tests verify real vault pairs render in Match mode (never biology demo cards), scope switching, New round, empty state, and accessible widget names

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Run with `RUST_MIN_STACK=16777216` and verify `assert_all_named`.

### Dependencies

- `STORY-0245`, `TASK-0303`
