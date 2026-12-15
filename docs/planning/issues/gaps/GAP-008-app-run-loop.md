---
id: GAP-008
type: gap
title: "The app group only greets; there is no run loop to drive"
status: planned
resolution: null
priority: low
area: cli
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-002]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [crate-cli]
created: 2026-12-03
updated: 2026-12-03
---

# GAP-008: The app group only greets; there is no run loop to drive

## Current state

`app greet` prints the greeting. The template has no application logic, so there is nothing for an `app run` command to start or stop.

In StudyFrog (since DEC-0023), the `studyfrog` binary in `crates/studyfrog-app` still parses its own arguments
(the window, `--mcp`, `--control-stdio`, `ctl`, `script`, `logs`) and does not hand them to `studyfrog-cli`.

## Desired state

The prompt asks for `app` to run and operate the application, and for the application's binary to be a thin
wrapper that hands its arguments to the cli crate (docs/prompts/standard-crates.md). In StudyFrog that means
`app` commands for the window, the control protocol, MCP and scripts, with `studyfrog-app`'s `main` delegating.

## Impact

The cli can be exercised, but it cannot yet drive a real application.

## Resolution

Open. Add `app run` once a project defines what running means. Until then the template stays honest about it.
