---
id: MS-023
type: milestone
title: "Agentic starter structure"
status: active
target_date: null
references: [https://github.com/louisgoodnews/agentic-starter-for-rust]
created: 2026-12-03
updated: 2026-12-03
---

# MS-023: Agentic starter structure

Epics join this milestone by setting `milestone: MS-023` in their own frontmatter.

## Goal

StudyFrog follows the structure of the agentic-starter-for-rust template: its planning system, rules,
agent contract, per-item source documentation and standard crates.

## Exit criteria

- [ ] Every epic in this milestone is closed
- [ ] `scripts/check.sh` runs the template's planning, source and agent checks and passes

## Out of scope

- Renumbering existing items to three-digit IDs. Commit footers in the history name the four-digit IDs.

## Risks

- 720 `.rs` files are over the template's 150-line limit. They are listed in a baseline that may only
  shrink, tracked as a gap, so the limit holds for new and changed files from the start.
