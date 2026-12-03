---
id: TASK-0075
type: task
title: "Stack settings in the index"
status: done
resolution: completed
priority: medium
story: STORY-0034
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [0fc548ec, 57028a51]
pull_requests: []
labels: [m3, md, core, store]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0075: Stack settings in the index

## Description

**Owner decision (2026-10-30): settings live in TOML files, not front-matter** (ADR 0007, Proposed). The service must not re-parse files at record time, so settings are indexed.

Stack settings in the index.

## Definition of done

- [x] `_stack.toml` (scheduler, request_retention, daily limits) and `studyfrog.toml` are parsed, validated and rendered by the new `studyfrog-config` crate; `StackSettings`/`VaultSettings` live in core
- [x] Migration v3 adds `stack_identity` (from `_stack.md`), `stack_config` (synced from `_stack.toml`) and the view `stack_setting`
- [x] Store can answer: which stack and scheduler does an item use
- [x] Unknown keys are errors with line numbers; render then parse is the identity (property test)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`stack_identity` cascades with its `_stack.md`; `stack_config` is keyed by folder and re-read only when the file's size or mtime moves (one `stat` per stack). `poll_changes` includes the settings files in its fingerprint. Invalid files store their error and fall back to the vault defaults. `_stack.toml` without `_stack.md` is ignored.

### Dependencies

TASK-0074 (shares migration v3).
