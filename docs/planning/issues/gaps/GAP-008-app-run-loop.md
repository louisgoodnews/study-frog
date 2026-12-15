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
updated: 2026-12-15
---

# GAP-008: The app group only greets; there is no run loop to drive

## Current state

`app greet` prints the greeting. The template has no application logic, so there is nothing for an `app run` command to start or stop.

In StudyFrog (since DEC-0023), the `studyfrog` binary in `crates/studyfrog-app` still parses its own arguments
(the window, `--mcp`, `--control-stdio`, `ctl`, `script`, `logs`) and does not hand them to `studyfrog-cli`.

Decided by DEC-0068 (option A): the headless daemon `studyfrog --control-stdio --daemon` is the run loop and is named
`app run`; it gets a quit request and a clean stop on SIGINT and SIGTERM. The cli crate is not changed.

## Done (merged in PR #20: `d937df1`, branch `gap/gap-008-app-run`)

- `studyfrog app run [--vault PATH] ...` routes to the daemon (`studyfrog-app/src/app_run.rs`, dispatched in `main.rs`).
  The name lives in the binary, so `studyfrog-app` does not depend on `studyfrog-cli`, and the cli is not wired in.
- `quit` control request: `Command::Quit` (`control_cmd.rs`), parsed by `control_parse.rs` the way `query` and `search`
  are (words and JSON), classed as a write in `control_policy.rs`, listed in `control_help/session.rs`.
- The run loop moved to `control_loop.rs` (`engine_loop`, re-exported by `control_engine`). An allowed `quit` answers
  `{"stopping": true}` and ends the loop; a refused one answers its error and the daemon keeps running.
  A window refuses `quit` (`control_plan/screens.rs`).
- Signals: `control_stop.rs` sends `Job::Quit` on SIGINT or SIGTERM (`signal-hook` 0.3, a dependency of `studyfrog-ui`).
  P10 note: a hand-written handler would need `unsafe` (forbidden workspace-wide, P9), so the crate is used.
- The help table moved `notices`, `dismiss | close` and `settle` into `control_help/session.rs` to make room in
  `control_help.rs` (now 237 lines, below its baseline of 242).

## Not done

- The `quit` reply race is verified: a built daemon answered `ctl quit` and exited in 11 of 11 runs, with the
  100 ms grace sleep removed (clippy forbids the sleep). The earlier "guess" is no longer open.
- The signal path is not verified: SIGINT and SIGTERM to the daemon have not been sent and checked.
- No integration test yet for `quit`, `app run` routing, or the signal path.
- Option B (the DEC-0023 end state: `studyfrog-app` hands argv to `studyfrog-cli`) stays open, as DEC-0068 says.

## Desired state

The prompt asks for `app` to run and operate the application, and for the application's binary to be a thin
wrapper that hands its arguments to the cli crate (docs/prompts/standard-crates.md). In StudyFrog that means
`app` commands for the window, the control protocol, MCP and scripts, with `studyfrog-app`'s `main` delegating.

## Impact

The cli can be exercised, but it cannot yet drive a real application.

## Resolution

Planned: DEC-0068 is accepted, the code is merged (PR #20) and the gate passes on the merged head `6a07794b`.
The item closes after a verified SIGINT or SIGTERM stop of the daemon.
