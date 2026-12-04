---
id: BUG-0065
type: bug
title: "Board view never loads: 'no randomness available' error"
status: open
resolution: null
severity: major
priority: high
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0066, GAP-012]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [windows, ui, randomness]
created: 2026-12-04
updated: 2026-12-04
---

# BUG-0065: Board view never loads: 'no randomness available' error

## Observed behaviour

On Windows, the Board view stays on 'Loading the board…' and the status bar shows
'no randomness available: Das System kann den angegebenen Pfad nicht finden. (os error 3)'.

## Expected behaviour

The board loads.

## Steps to reproduce

1. On Windows, open StudyFrog and click Board in the sidebar.

## Notes

Same root cause as BUG-0066: code reads `/dev/urandom` (`crates/studyfrog-service/src/create.rs`,
`crates/studyfrog-net/src/mcp_http.rs`), which does not exist on Windows. Use the OS random source instead.

## Note

Same root cause as BUG-0066, fixed in 1eaa74ba. Not yet checked in the running app; close this once the board loads.
