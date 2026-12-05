---
id: BUG-0065
type: bug
title: "Board view never loads: 'no randomness available' error"
status: fixed
resolution: fixed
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
commits: [1eaa74ba31c9443c2fd7b09e14260f59cc473caa]
pull_requests: []
labels: [windows, ui, randomness]
created: 2026-12-04
updated: 2026-12-05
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

## Verification

Checked 2026-12-05 on Windows 11 with a debug build of `origin/merge/agentic-starter` at 0cfa597e
(which contains fix 1eaa74ba), in a scratch `STUDYFROG_HOME` and a scratch vault. The user's data was not touched.

- The Board screen opens with `nav board` and the state reports `screen: board` with no error notice.
- `board` returns four columns (Backlog, Doing, Review, Done) and `board list` shows the cards.
- `stack create "Verify BUG-0066 stack"` succeeds (notice "Created ...").
- `board add ... --column Backlog` succeeds.
- `item create card ... --stack verify-bug-0066-stack` succeeds, and the card appears in Backlog.
- A screenshot of the Board screen (`studyfrog --screenshot ... --screen board`, same scratch home) shows the
  columns and the created cards, with no 'Loading the board…' text and no 'no randomness available' error.
- The scratch log (`logs/studyfrog.log`) contains no "randomness" text.

Not done: I did not click through a live window, because the Windows control socket is Unix-only. The
screenshot and the headless control runs use the same app code, but the click path itself was not exercised.
