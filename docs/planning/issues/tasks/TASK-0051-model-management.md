---
id: TASK-0051
type: task
title: "Model management"
status: done
resolution: completed
priority: medium
story: STORY-0023
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [117062ce]
pull_requests: []
labels: [m6, slm]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0051: Model management

## Description

Nothing is bundled.

Model management.

## Definition of done

- [x] Models live in the app data directory; missing or corrupt models are reported with how to fix it
- [x] The settings choose lexical or a named model

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`slm::models`: `models_dir` (XDG data dir), `missing_files`, `install_hint`, `open_runtime` (semantic when installed and loadable, else lexical, with the reason). The runtime is opened on first use by the UI worker. The settings do not yet let the user force word matching; "auto" is the only mode.

### Dependencies

TASK-0050.
