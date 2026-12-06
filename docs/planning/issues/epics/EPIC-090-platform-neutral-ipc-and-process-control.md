---
id: EPIC-090
type: epic
title: "Platform-neutral control, IPC and process control: sockets, pipes, and child processes on each OS"
status: backlog
resolution: null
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
updated: 2026-12-06
---

## Acceptance criteria

- [ ] The control protocol (studyfrog ctl, --control-stdio, the MCP HTTP server) works on Windows with the same requests and answers as on Unix
- [ ] Script runs time out and kill their whole child tree on every platform, with a test on each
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
- [ ] Control protocol answers match on Windows and Linux for the same requests (test with the same request fixture)
- [ ] A script that starts a child and never ends is killed with its child on each platform (test per platform)
- [ ] "Open logs folder" and "Open exported file" work on Windows, macOS and Linux (checked by hand and by a unit test of the command chosen)
- [ ] ADR records the Windows IPC choice (named pipe or loopback TCP) and its security model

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
