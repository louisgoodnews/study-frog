---
id: GAP-006
type: gap
title: "Crash reports omit the redacted configuration and recent log lines"
status: open
resolution: null
priority: medium
area: debugging
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-007]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [crate-debugging]
created: 2026-12-03
updated: 2026-12-03
---

# GAP-006: Crash reports omit the redacted configuration and recent log lines

## Current state

A crash report holds the version, time, arguments, message, location and backtrace. It does not hold the logging configuration, and it does not hold the last log lines.

## Desired state

The prompt asks for the redacted configuration and the last log lines in every report.

## Impact

A report shows where the panic happened but not what the program was doing or how it was set up.

## Resolution

Open. The configuration needs to be passed into `HookSettings`. The recent lines need a bounded buffer in the logging crate.
