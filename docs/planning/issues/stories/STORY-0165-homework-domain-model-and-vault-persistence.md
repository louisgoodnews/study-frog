---
id: STORY-0165
type: story
title: "Homework Data Model, Lifecycle, and Vault Persistence"
status: done
resolution: completed
priority: medium
epic: EPIC-056
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [8874eaa7]
pull_requests: []
labels: [m14, calendar, store]
estimate: 5
created: 2026-11-18
updated: 2026-11-21
---

# STORY-0165: Homework Data Model, Lifecycle, and Vault Persistence

## User story

Implement the core data structures and serialization logic for homework items:
- Define `HomeworkItem`, `HomeworkPriority`, and `HomeworkStatus` (`NotStarted`, `InProgress`, `Completed`).
- Provide pure validation functions ensuring non-empty titles, valid date/time bounds, and positive duration estimates.
- Support file-based persistence inside the vault maintaining compatibility with the existing local-first storage architecture.

## Acceptance criteria

- [x] Pure Rust data model for HomeworkItem with validation in crates/studyfrog-calendar
- [x] Support for title, course/subject ID, due date, start date, estimated minutes, priority, checklist, and notes
- [x] Deterministic serialization to vault storage (.studyfrog/homework.toml or stack-relative frontmatter)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Homework items require a formal domain representation with strict validation and vault-backed persistence before they can be scheduled or rendered in the UI.

### Design Notes

Keep all types pure with zero inherent `impl` blocks (Invariant P1) and maximum 250 LOC per file (Invariant P6).

**Built (2026-11-21):** the model and validation are in `studyfrog-calendar::homework`. Items are
stored in the vault's SQLite store like timetable entries (schema step 29: `homework_item`,
`homework_step`, `homework_fired`). `studyfrog-store::homework_toml` gives the deterministic TOML
form (due order, then id) that `.studyfrog/homework.toml` exports use. Writing that file on every
save is not wired yet.

### Dependencies

EPIC-056
