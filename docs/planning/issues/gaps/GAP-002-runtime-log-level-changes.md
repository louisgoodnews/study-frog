---
id: GAP-002
type: gap
title: "Log levels cannot be changed in a running process"
status: resolved
resolution: delivered
priority: medium
area: logging
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [GAP-001]
duplicate_of: null
references: [docs/decisions/DEC-0023-adopt-the-template-standard-crates.md, docs/decisions/DEC-0024-live-log-rules.md, docs/decisions/DEC-0048-log-directive-control-command.md]
commits: [18c4adc]
pull_requests: []
labels: [crate-logging, crate-cli]
created: 2026-12-03
updated: 2026-12-14
---

# GAP-002: Log levels cannot be changed in a running process

## Current state

`cli log parse` shows what a directive would do, but the level set at start-up is fixed for the
life of the process.

## Desired state

A developer can raise the level of one file in a running process through the cli crate, without a
restart.

## Impact

Diagnosing an intermittent fault means a restart with new settings, which can hide the fault.

## Resolution

Delivered (closed 2026-12-14 by the coordinator, from the code on main): `log show` and `log set <directives>` on the
control protocol change the log levels of a running instance without a restart, as DEC-0048 (accepted) designs.
Code: `crates/studyfrog-ui/src/control_log.rs`; tests: `crates/studyfrog-ui/tests/control_log.rs`. Both arrived in
commit 18c4adc, whose subject names the wizard and window-shell text migration, so this item was not closed then.
The changelog entry is under `[Unreleased]` (`GAP-002`, DEC-0048), and CI (`check`) passes on main. The history
below is kept as written.


In progress (2026-12-04). Done: the logging crate has a `LogHandle` (`Guard::handle`) and `set_directives`,
which change the rules of the running subscriber (DEC-0024; `crates/studyfrog-logging/src/handle.rs`, tests in
`handle/tests/mod.rs`, including a test that a debug event passes after the change). Still open: a control
channel the cli can reach, so `studyfrog ctl` or the app can send a directive to the process. Not checked
on the Linux gate (`scripts/check.sh`), which this Windows session cannot run; the logging crate passes
`cargo test`, `cargo clippy -D warnings` and `cargo fmt --check` here.

Update (2026-12-07): the control channel is not built. Adding a `log` command is a new command and a new
auth rule, so it is proposed in DEC-0048 (status proposed) and waits for the owner. Reuse is planned: the
socket and `control_conn::answer` of `studyfrog-ui`, with the `LogHandle` passed from `studyfrog-app`.
Still open: (1) owner decision on DEC-0048 (script sockets, the stdio session, persistence); (2) the
`log set` / `log show` command, its parse arm, the `ConnCtx` field and tests, after acceptance; (3) the
Linux gate for the app crate. No code changed under this item yet.
