---
id: BUG-0066
type: bug
title: "Creating an item fails with 'no randomness available'"
status: fixed
resolution: fixed
severity: critical
priority: high
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0065, GAP-012]
duplicate_of: null
references: []
commits: [1eaa74ba]
pull_requests: []
labels: [windows, ui, randomness]
created: 2026-12-04
updated: 2026-12-05
updated: 2026-12-04
---

# BUG-0066: Creating an item fails with 'no randomness available'

## Observed behaviour

In the Create dialog, filling in a title and pressing Create shows the error
'no randomness available: Das System kann den angegebenen Pfad nicht finden. (os error 3)' and nothing is created.

## Expected behaviour

The item is created.

## Steps to reproduce

1. On Windows, click + Create.
2. Enter a title and press Create.

## Notes

Same root cause as BUG-0065: `/dev/urandom` is read in `crates/studyfrog-service/src/create.rs`.

## Resolution

Fixed in 1eaa74ba: `fresh_id_source` and the MCP ephemeral token read the system RNG through `getrandom::fill`, not `/dev/urandom`. The create tests pass 5 of 5 on Windows.
