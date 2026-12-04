---
id: GAP-006
type: gap
title: "Crash reports omit the redacted configuration and recent log lines"
status: resolved
resolution: delivered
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
updated: 2026-12-04
---

# GAP-006: Crash reports omit the redacted configuration and recent log lines

## Current state

A crash report holds the version, time, arguments, message, location and backtrace. It does not hold the logging configuration, and it does not hold the last log lines.

## Desired state

The prompt asks for the redacted configuration and the last log lines in every report.

## Impact

A report shows where the panic happened but not what the program was doing or how it was set up.

## Resolution

Resolved (2026-12-04). A crash report now holds the effective logging configuration (JSON) and the last 200 log lines, kept in memory by `studyfrog_logging::RecentLayer` behind the same filter as the sinks. The panic hook reads both (`HookSettings::config`). Tested in `crates/debugging/src/crash/tests/mod.rs` and `crates/logging/src/recent/tests/mod.rs`.
