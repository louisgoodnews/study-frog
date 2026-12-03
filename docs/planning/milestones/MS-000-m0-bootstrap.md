---
id: MS-000
type: milestone
title: "M0 Bootstrap"
status: released
target_date: 2026-10-31
references: [docs/planning/history/roadmap/ROADMAP.md]
created: 2026-12-03
updated: 2026-12-03
---

# MS-000: M0 Bootstrap

Epics join this milestone by setting `milestone: MS-000` in their own frontmatter.

## Goal

Workspace, guardrails and documentation exist; nothing else.

## Exit criteria

- [x] Every epic in this milestone is closed
- [x] Released as 0.1.0

## Out of scope

Not recorded before the move to `docs/planning/`.

## Risks

Not recorded before the move to `docs/planning/`.

## Plan (from docs/roadmap/M0-bootstrap.md)

**Goal:** Workspace, guardrails and documentation exist; nothing else.

**Entry criteria:** Repository exists with an initial commit.

### Epics, stories, tasks

- **EPIC-001** Workspace and guardrails
  - **STORY-0001** Workspace skeleton
    - TASK-0001 Convert to Cargo workspace
    - TASK-0002 Create crate skeletons with doc comments
    - TASK-0003 Dependency-direction check script
  - **STORY-0002** Guardrail scripts
    - TASK-0004 scripts/check.sh
    - TASK-0005 scripts/linecount.sh
    - TASK-0006 impl-block scan for P1
- **EPIC-002** Documentation library
  - **STORY-0003** Core docs and ADRs
    - TASK-0007 Vision, architecture, principles, glossary
    - TASK-0008 ADRs 0001-0005
  - **STORY-0004** Roadmap and issue tracking
    - TASK-0009 Roadmap and phase files
    - TASK-0010 Issue format and README
    - TASK-0011 Specs, research, contributing guides

### Exit criteria

- [x] `cargo check --workspace` passes with all 12 crates
- [x] `scripts/check.sh` runs fmt, clippy, test, line-count and exits 0 on the tree
- [x] `scripts/check.sh` fails when a `.rs` file exceeds 250 lines (demonstrated)
- [x] Dependency-direction check fails on a forbidden edge (demonstrated)
- [x] All docs in the required tree exist; ADRs 0001-0005 written
- [x] M0 issues seeded in `docs/issues/`

### Out of scope

Everything listed under later phases in [ROADMAP](../history/roadmap/ROADMAP.md).

### Risks

See ADRs and `STATUS.md` for open decisions affecting this phase.
