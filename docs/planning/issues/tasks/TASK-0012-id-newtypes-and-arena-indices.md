---
id: TASK-0012
type: task
title: "Id newtypes and arena indices"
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
commits: [f3f7ef2d]
pull_requests: []
labels: [m1, core]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0012: Id newtypes and arena indices

## Description

`Uid` is the ULID bits persisted in front-matter (parsing and formatting belong to studyfrog-md). `Idx<T>` is an in-memory handle into an `Arena<T>`; it is never persisted.

Id newtypes and arena indices.

## Definition of done

- [x] `Uid` (128-bit stable id) and `Idx<T>` (typed u32 arena index) are data-only types
- [x] Generic `Arena<T>` with free functions: push, get, get_mut, len, iter
- [x] Idx is Copy/Eq/Ord/Hash for every T (no T bounds)
- [x] proptests: push/get round-trip, indices sequential, ordering matches raw
- [x] No inherent impl blocks; files under 150 lines

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Manual trait impls for `Idx<T>` (derive would add `T: Trait` bounds); each body delegates to the raw index. `PhantomData<fn() -> T>` keeps Idx Send/Sync regardless of T.

### Open Questions

Should Idx carry a generation counter once deletion exists? Defer until an entity needs removal.
