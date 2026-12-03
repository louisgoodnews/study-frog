---
id: TASK-0013
type: task
title: "Stack, Note, Card, Question structs"
status: done
resolution: completed
priority: medium
story: STORY-0005
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [7577b748, 26009f33]
pull_requests: []
labels: [m1, core]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0013: Stack, Note, Card, Question structs

## Description

Item kinds from the glossary.

Stack, Note, Card, Question structs.

## Definition of done

- [x] Plain structs matching docs/specs/markdown-schema.md fields
- [x] Each has a `uid: Uid`; cross references use `Uid` (persisted) or `Idx<T>` (in memory)
- [x] No behaviour blocks

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Data only; no parsing here. **Decision (owner, 2026-10-30): separate arenas per kind, no `Item` enum.** `Library` holds `Arena<Stack|Note|Card|Question>`; items point to their stack by `Idx<Stack>`. Common fields live in a `Meta` struct (composition). Timestamps are `UnixMs(i64)` so `core` stays dependency-free.

### Dependencies

TASK-0012.

### Open Questions

None. Remaining per-stack SRS overrides are added with the SRS parameter type (TASK-0016).
