---
id: TASK-0004
type: task
title: "scripts/check.sh"
status: done
resolution: completed
priority: medium
story: STORY-0002
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m0, tooling]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0004: scripts/check.sh

## Description

Part of STORY-0002.

scripts/check.sh.

## Definition of done

- [x] Runs fmt --check, clippy -D warnings, test, linecount, check-deps, check-impls
- [x] Exits non-zero on first failure

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Uses `--all-targets` for clippy so benches and tests are linted later.

### Dependencies

Parent story STORY-0002.
