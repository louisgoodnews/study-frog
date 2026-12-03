---
id: TASK-0038
type: task
title: "Stack browser"
status: done
resolution: completed
priority: medium
story: STORY-0017
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [2fbb4d00]
pull_requests: []
labels: [m4, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0038: Stack browser

## Description

Reads from the index (`list_items`); writes go through new service use cases (`create_stack`, `create_card`) that render with `studyfrog-md`, never overwrite (numbered names), validate (single-line title, front and back required, a front containing a `???` line is refused), reindex immediately and re-prime the poll. New ids are ULIDs composed in-house from the clock and `/dev/urandom` (`compose_ulid`, `fresh_id_source`). Pure browser logic is in `ui/src/browse.rs`.

Stack browser.

## Definition of done

- [x] List stacks and items with search by title
- [x] Create stack and card from the UI (writes Markdown via studyfrog-md)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The item list is a plain scroll area for now; virtualisation is deferred until a stack with thousands of items shows it is needed (the list is already filtered before drawing).

### Dependencies

TASK-0037.
