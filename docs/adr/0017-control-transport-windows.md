# ADR 0017: Control protocol transport on Windows: loopback TCP with a token

- Status: **Accepted** (2026-12-03, by the owner)
- Date: 2026-12-03
- Related: EPIC-086, EPIC-087, M15, `docs/research/control-transport-windows.md`, ADR 0001 (layering), P9 (`unsafe` forbidden)

## Context

The control protocol (JSON Lines: one request per line, one answer per line) is served on a Unix domain socket at
`run/control.sock`. The file is `0600` inside a `0700` `run/` directory, so only the user can connect. On Windows that
code is compiled out, so `studyfrog ctl`, `--control-stdio` and the window's control server do not work there.

The research (`docs/research/control-transport-windows.md`) compared a Windows named pipe with loopback TCP and a token.
A named pipe with an owner-only access list needs Win32 calls, and `unsafe` is forbidden workspace-wide (P9). The
standard library does not expose named pipes or Unix sockets on Windows in stable Rust. Loopback TCP needs only
`std::net`, and the token pattern already exists in `studyfrog-net` (`mcp_http.rs`).

## Decision

1. **Windows** serves the control protocol on `127.0.0.1` at an ephemeral port, with a 256-bit random token (`getrandom`,
   hex-encoded). A client sends the token as its first line; the server compares it in constant time and closes the
   connection on a mismatch. Only then is the request read.
2. **Linux and macOS** keep the Unix domain socket as it is. No behaviour changes there.
3. The endpoint (address and token) is written to `run/control.json` (`socket` and `token` fields). `studyfrog ctl`
   reads it, so the user-facing commands and their output are the same on every platform.
4. The token helpers live in `studyfrog-ui` (`control_token.rs`), not in `studyfrog-net`, so the UI does not depend on
   the network crate (ADR 0001 layering).

## Security model

- **Access control is the token**, not the socket. Any local process that can read `control.json` can drive the instance,
  including destructive commands when the policy allows them. The token is therefore as sensitive as the file that holds it.
- **File protection on Windows.** The standard library cannot set an owner-only ACL (only the read-only flag). The `run/`
  directory is under the user's application home, which Windows creates with the user's default profile ACL (readable by
  the user and administrators). This relies on that default and is **not** an enforced owner-only ACL. Hardening it needs
  Win32 security calls, which need an ADR under P9. This is recorded as an open follow-up under EPIC-087.
- **Other local accounts** cannot read a profile directory under the default ACL; that is the boundary this decision depends on.
- **Loopback only.** The listener binds `127.0.0.1`, never `0.0.0.0`, so other machines cannot connect.
- **Token lifetime.** A token is generated at each start and removed with `control.json` when the instance stops.

## Consequences

- One ADR-level exception to the Unix socket model: Windows has a port and a token, Linux has a path and file modes.
  The request and answer protocol is identical on both.
- `studyfrog ctl --socket PATH` remains a Unix option. On Windows `ctl` reads the endpoint from `run/control.json`.
- The script socket (`script_socket.rs`, `script_cli.rs`) is not moved in this decision. It stays Unix-only until its own
  story (EPIC-086) decides the same way for the Python client.

## Acceptance tests (to pass before the decision is marked done)

- A request sent with the right token is answered; a wrong or missing token gets no answer (both on Linux and Windows,
  since the TCP path is compiled and tested on every platform).
- `control.json` names the port and the token while the instance runs, and both are gone after it stops.
- On Windows: `studyfrog ctl`, `--control-stdio` and the window control answer `state`, on a clean Windows 11 profile
  (the firewall prompt is checked there; the research expects none for a loopback-only listener).
