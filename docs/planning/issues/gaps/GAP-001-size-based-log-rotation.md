---
id: GAP-001
type: gap
title: "Log files roll by time only, not by size"
status: resolved
resolution: delivered
priority: low
area: logging
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-002]
duplicate_of: null
references: [docs/decisions/DEC-0023-adopt-the-template-standard-crates.md]
commits: [82ce6e96, 968122ea]
pull_requests: [36]
labels: [crate-logging]
created: 2026-12-03
updated: 2026-12-20
---

# GAP-001: Log files roll by time only, not by size

## Current state

The chosen file appender (`tracing-appender`) rolls files by time. It does not roll by size.

## Desired state

The prompt asks for rolling by size or by time. A size limit would bound the disk use of a single
busy hour.

## Impact

A busy process can write one large file within a single rolling period.

## Resolution

Open. Time-based rolling meets the acceptance criteria of the template's logging story (agentic-starter-for-rust STORY-003). Size-based rolling needs its own
appender, to be planned when a project needs it.

## Notes

- 2026-12-20 (AGT-208; status `planned`, because the gap statuses have no `in-progress`, branch `task/gap-001-size-rotation`): size rotation added as `Rotation::Size`, with a
  writer in `studyfrog-logging` (`sink/size.rs`). Defaults: 5 MiB limit (`SIZE_LIMIT_BYTES`, the application log's
  limit), files kept = the existing `keep` setting, current file `<prefix>.log`. Recorded in DEC-0089. Not built:
  the build and tests run in the final wave (DEC-0087).
