---
id: MS-008
type: milestone
title: "M8 Extensibility, UI rework and knowledge workspace"
status: released
target_date: 2026-10-31
references: [docs/planning/history/roadmap/ROADMAP.md]
created: 2026-12-03
updated: 2026-12-03
---

# MS-008: M8 Extensibility, UI rework and knowledge workspace

Epics join this milestone by setting `milestone: MS-008` in their own frontmatter.

## Goal

Explicit extension points and release readiness.

## Exit criteria

- [x] Every epic in this milestone is closed
- [x] Released as 0.1.0

## Out of scope

Not recorded before the move to `docs/planning/`.

## Risks

Not recorded before the move to `docs/planning/`.

## Plan (from docs/roadmap/M8-extensibility-and-plugin-boundaries.md)

**Goal:** Explicit extension points and release readiness.

**Entry criteria:** M1-M7 exit met.

### Epics, stories, tasks

- **EPIC-016** Plugin boundaries
  - **STORY-0030** Extension traits
    - TASK-0063 Define extension points
    - TASK-0064 Registry as plain data
  - **STORY-0031** Example extension
    - TASK-0065 Example card type or importer
- **EPIC-017** Release hardening
  - **STORY-0032** Performance and packaging
    - TASK-0066 Profiling pass
    - TASK-0067 Linux packaging

- **EPIC-020** UI rework (added after the owner tried the app)
  - **STORY-0036** Top bar and sidebar
    - TASK-0093 Top bar, sidebar and menus
    - TASK-0094 Global search
    - TASK-0095 Notification list
  - **STORY-0037** Create dialog, nested stacks and a gentler first launch
    - TASK-0096 Nested stacks and one creation use case
    - TASK-0097 Create dialog
    - TASK-0098 A clickable notification on first launch
    - TASK-0099 Stack tree in the library and in run setup

### Exit criteria

- [x] Documented extension traits exist for card types and importers
- [x] An example extension is built without modifying core crates
- [x] Profiling pass done; all benchmarks within budget
- [ ] Linux package (AppImage or Flatpak) builds from CI (the AppImage builds and starts locally; the CI workflow has not run yet)

### Out of scope

Everything listed under later phases in [ROADMAP](../history/roadmap/ROADMAP.md).

### Risks

See ADRs and `STATUS.md` for open decisions affecting this phase.
