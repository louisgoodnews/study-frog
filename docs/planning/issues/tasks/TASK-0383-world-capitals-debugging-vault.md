---
id: TASK-0383
type: task
title: "Add a world-capitals debugging vault: cards, questions, notes, aliases and references"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/decisions/DEC-0064-a-committed-world-capitals-debugging-vault.md, docs/specs/markdown-schema.md]
commits: [a274f7ec]
pull_requests: []
labels: [tooling, docs]
created: 2026-12-14
updated: 2026-12-16
---

# TASK-0383: Add a world-capitals debugging vault: cards, questions, notes, aliases and references

## Description

The owner asked for a debugging vault of the world's capitals. A small committed vault with every document kind the
rehearsal and browse screens show, so manual debugging and screenshots start from the same content (DEC-0064).

## Definition of done

- [x] `examples/vaults/world-capitals/`: a stack per continent, a reversible card per country, overview notes, an index
  note in the Inbox, and a Tricky capitals stack of questions that references the matching cards
- [x] `scripts/vault/gen_capitals.py` rewrites it from `capitals_data.py` with a fixed seed
- [x] `crates/studyfrog-md/tests/example_vault.rs` passes (4 tests; a broken link and a card without `???` both fail it): every file parses, ids and titles unique, links and references resolve
- [x] `scripts/check.sh` passes; CHANGELOG names TASK-0383
