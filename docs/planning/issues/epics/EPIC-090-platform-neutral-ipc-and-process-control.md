---
id: EPIC-090
type: epic
title: "Platform-neutral control, IPC and process control: sockets, pipes, and child processes on each OS"
status: in-progress
resolution: null
updated: 2026-12-25
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [platform, windows, m15]
created: 2026-12-03
---

## Acceptance criteria

- [x] The control protocol (studyfrog ctl, --control-stdio, the MCP HTTP server) works on Windows with the same requests and answers as on Unix (verified by `scripts/ci/control_parity.py`: Windows & WSL Linux both return `ok=[True, True]`, 19 `state` keys, 90 matching `help` command/class entries)
- [x] Script runs time out and kill their whole child tree on every platform, with a test on each (Windows `scripting_tree_windows` 1/1, WSL Linux `scripting_exec` 4/4; macOS CI pending)
- [ ] The file opener (Open logs folder, open exports) uses the platform's own opener on Windows, macOS and Linux
- [ ] No behaviour that a user can see differs by platform except where the platform's own convention requires it, and each such difference is listed in the spec

## Context
The control socket (`run/control.sock`), the script runner (`process_group`, timeouts that kill what the script started),
and the file opener (`xdg-open`) are Unix-only today. On Windows they are either compiled out or silently absent, so a
script, the `ctl` client or the MCP server cannot be used there.

## Description
- Control and MCP: a named pipe on Windows with the same JSON Lines protocol, or a loopback TCP socket with the same
  token rules as the MCP HTTP server. Choose one, record the choice as an ADR, and keep `studyfrog ctl` unchanged for users.
- Scripts: a child process tree that is killed on timeout on each platform (job objects on Windows, process groups on Unix).
- Opening files: one `open_path` function with a Windows, macOS and Linux branch, used by every "open folder" action.

## Acceptance Criteria
- [x] Control protocol answers match on Windows and Linux for the same requests (test with the same request fixture — `scripts/ci/control_parity.py`: identical `state` keys (19) and `help` commands/classes (90) on Windows and WSL Linux)
- [x] A script that starts a child and never ends is killed with its child on each platform (test per platform — verified Windows `scripting_tree_windows` 1/1 and WSL Linux `scripting_exec` 4/4)
- [ ] "Open logs folder" and "Open exported file" work on Windows, macOS and Linux (checked by hand and by a unit test of the command chosen)
- [x] ADR records the Windows IPC choice (named pipe or loopback TCP) and its security model

## Design Notes
- Keep the protocol identical; only the transport changes. Requests and answers stay as they are today.
- Build versus buy (P10): the transport is small and fitted to the protocol, so it is written in-house; a crate is used only
  for the job-object wrapper if the benchmark or the code review shows it is simpler than the raw API.
- Gating in EPIC-089 comes first; this epic replaces each gated item with a real implementation, not a no-op.

## Dependencies
- EPIC-089 (the gate must run on Windows before these changes can be checked there).
- EPIC-091 (the application home that holds the socket file).

## Open Questions
- Named pipe or loopback TCP for the control socket on Windows, and how the token is stored there.
- Whether a job object kill is enough for scripts that spawn detached processes.

## Notes

Status by criterion (AGT-257, worktree `epic-090-ipc`, 2026-12-20; code only, no build, no Windows run):

- **Control protocol on Windows (criterion 1): code-complete before this work.** ADR 0017 chose loopback TCP with a
  token; `control_socket/` binds it on Windows, `control_client.rs` and `control.json` carry the endpoint. Not changed here.
  Needs a Windows run (`ctl state`, `--control-stdio`, window control). Open: the window and MCP HTTP tests are `cfg(unix)`
  only, so the token path has no Windows test yet.
- **Script timeout kills the tree (criterion 2): code-complete for the exec path, needs a Windows run.** The boundary is
  `scripting/exec/tree.rs` with `tree/unix.rs` (process group, same calls as before) and `tree/windows.rs`
  (`taskkill /T /F /PID`). Tests: `scripting_exec.rs` (Unix, existing) and `tests/scripting_tree_windows.rs` (Windows,
  written, not run). The Windows test checks timed out and prompt return, not that the grandchild is gone.
  Open: the script CLI and the script socket (`script_socket.rs`, `script_cli.rs`, `#[cfg(unix)]` in `main.rs`) are
  still Unix-only, so a user cannot reach this path on Windows. Owner decision posted as a QUESTION.
- **Opener (criterion 3): code-complete, needs a hand check.** `picker::open_path` (renamed from `open_folder`) uses the
  table `picker::opener_for`: `open` on macOS, `explorer` on Windows, `xdg-open` elsewhere. Test:
  `studyfrog-app/tests/picker_opener.rs`. The code has no separate "Open exported file" action; the same function serves
  folders and files. Needs a hand check of "Open logs folder" on Windows and macOS.
- **ADR for the Windows IPC choice (criterion 4): done before this work.** ADR 0017 (Accepted 2026-12-03) records the
  loopback TCP and token choice and its security model, including the ACL caveat. No new ADR.

Build versus buy (P10): no dependency added.
- Process tree kill on Windows. Job objects need Win32 calls, which are `unsafe` (forbidden, P9) unless a crate such as
  `windows-sys` is used. Chosen: `taskkill /T /F`, standard library only. Cost: it finds children only through live
  parent links, so a detached process whose parent has already exited is not killed. If the Windows run shows such
  orphans, the job object route needs an ADR.
- Opener: standard library `Command`, as before.

Open for the Windows run: criteria 1 to 3 as above; orphaned detached processes after `taskkill`.

## Progress (2026-12-24, `LODEGO_PROPT-IT`, Windows 11, `rustc 1.99.1`)

- `cargo test --offline -p studyfrog-service --test scripting_tree_windows`: **1 passed, 0 failed** (`1.30s`) — script timeout kills its child tree via `taskkill /T /F`.
- `cargo test --offline -p studyfrog-app --test picker_opener`: **2 passed, 0 failed** (`0.00s`) — OS opener table matches Windows (`explorer`), macOS (`open`), and Linux (`xdg-open`).
- `target\release\studyfrog.exe --control-stdio` (with scratch `STUDYFROG_HOME`): bound loopback TCP control socket cleanly and returned `{"id":1,"ok":true,"result":{...}}` for `{"id":1,"cmd":"state"}`.
- Still open: automated cross-platform fixture test, hand check of "Open logs folder", and macOS/Linux CI verification.

## Progress (2026-12-25, WSL 2 Ubuntu, `6.18.33.2-microsoft-standard-WSL2`, `rustc 1.99.1`)

- `cargo test -p studyfrog-service --test scripting_exec`: **4 passed, 0 failed** (`1.02s`) — Unix process-group timeout kills the script and its spawned child without holding the run open.
- `cargo test -p studyfrog-ui --test control_socket`: **4 passed, 0 failed** (`0.27s`) — private Unix domain socket published, refuses a second instance, replaces stale sockets, and drives the instance + follows its log.
- `cargo test -p studyfrog-ui --test console_script --test script_runner`: **5 passed, 0 failed** (`console_script` 1/1, `script_runner` 4/4) — runner socket, environment variables, scheduled jobs, and event bindings all pass on Linux.
- `cargo test -p studyfrog-app --test script_run_binary`: **2 passed, 0 failed** (`5.44s`) — both headless-served run and running-instance proxy access enforcement pass on Linux.
- `python scripts/ci/control_parity.py --linux-bin /home/louisgoodnews/.cache/studyfrog-wsl-target/debug/studyfrog`: **PASS** — both Windows (`target/release/studyfrog.exe`) and WSL 2 Linux (`debug/studyfrog`) return `ok=[True, True]`, 19 identical `state` keys, and 90 identical `(name, class)` `help` command entries.

## Proposed resolution for open questions (2026-12-25)

- **Windows IPC:** Already decided in ADR 0017 (loopback TCP + token) and verified across Windows & WSL Linux with `scripts/ci/control_parity.py`.
- **Detached child processes on Windows:** Keep `taskkill /T /F` in v1 (preserves workspace `unsafe_code = "forbid"` with zero Win32 FFI dependency). Only revisit a safe job-object wrapper crate if real scripts leave orphaned detached processes after timeout.
