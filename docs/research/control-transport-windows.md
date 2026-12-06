# Control protocol transport on Windows

- Status: **Decided** (owner chose loopback TCP on 2026-12-03; recorded in ADR 0017)
- Date: 2026-12-03
- Related: EPIC-090 (acceptance criterion: the ADR records the Windows IPC choice and its security model),
  EPIC-089, M15, ADR 0013 (scripts over the control protocol), ADR 0009 (MCP).

## Question

The control protocol (JSON Lines: one request per line, one answer per line) runs over a Unix domain
socket at `<app home>/run/control.sock`. The script runner adds per-run sockets next to it. On Windows
the Unix socket code is compiled out, so `studyfrog ctl`, `--control-stdio` (for its socket side) and
the script sockets do not work.

Which transport should Windows use: (a) a Windows named pipe, or (b) loopback TCP on 127.0.0.1 with a
bearer token, the model the MCP HTTP server already uses? And should Linux move to the same transport,
or keep Unix sockets behind one platform boundary?

## Context

Code read (all paths relative to the repository root):

- `crates/studyfrog-ui/src/control_socket.rs`: binds `run/control.sock` with `run/` at 0700 and the socket
  at 0600 (`fs::set_permissions`, `PermissionsExt`); a socket that answers belongs to another instance;
  `run/control.json` (pid, socket path, mode, vault, version, `protocol: 1`) names the serving process.
  `release` removes both files only if the pid is ours. The module is Unix-only (`std::os::unix`).
- `crates/studyfrog-ui/src/script_socket.rs`: one socket per script run, `script-<pid>-<n>.sock`, at 0600
  in a 0700 directory. A proxy variant forwards allowed requests to the instance socket and refuses the
  rest (`allowed`, `ControlPolicy`). The socket path is given to the script as `STUDYFROG_SOCKET`.
- `crates/studyfrog-ui/src/script_cli.rs`: `answers()` probes the socket with `UnixStream::connect`;
  `start_headless` spawns `studyfrog --control-stdio --no-scripts` with the access flags and waits for
  `control.json`. The whole module uses Unix types.
- `crates/studyfrog-ui/src/control_client.rs`: `exchange()` is `#[cfg(unix)]`; the non-Unix branch
  returns "the control socket needs a Unix system". Flags `--socket PATH` and the default path are part of
  the user-visible CLI.
- `crates/studyfrog-net/src/mcp_http.rs`: the in-house precedent. It listens on 127.0.0.1 only
  (`loopback_addr`), checks `Host` and `Origin` (`host_allowed`, `origin_allowed`), requires
  `Authorization: Bearer` compared in constant time (`token_matches`), and makes the token with
  `getrandom::fill` (`ephemeral_token`, 32 bytes as hex).
- `crates/studyfrog-app/src/mcp_http.rs`: the token comes from `secrets.toml` `[keys] mcp_http`, else a
  fresh one is printed to stderr. Only the app crate depends on `studyfrog-net`; `studyfrog-ui` does not
  (its `Cargo.toml` depends on `studyfrog-service` and not on `studyfrog-net`).
- `docs/adr/0013-scripting-out-of-process.md`: the consequences state "The socket is Unix only, so
  scripting needs Linux or macOS (the stdio transport works anywhere)". The Python client connects to
  `run/control.sock` or to the path in `STUDYFROG_SOCKET`.
- `Cargo.toml` (workspace): `unsafe_code = "forbid"` under `[workspace.lints.rust]` (P9);
  `getrandom = "0.3"` is already a workspace dependency. `windows` is present in `Cargo.lock` only as a
  transitive dependency.
- `docs/DESIGN_PRINCIPLES.md`: P9 forbids `unsafe` workspace-wide, lifting it needs an ADR; P10 requires
  a comparison for any dependency; P8 is the dependency direction `app -> ui -> domain -> core`.

Consequence for P9: every Win32 call that creates a named pipe with a custom security descriptor is
`unsafe` in the `windows` crate (and in `windows-sys`). A named-pipe transport therefore either lifts
`unsafe_code` for one crate (an ADR is required) or depends on a crate that wraps the calls safely.
Loopback TCP uses `std::net` only.

## Options

### (a) Windows named pipe

- **Security model.** Access is decided by the pipe's DACL, not by a token. Microsoft's documented
  default (NULL security attributes) grants full control to LocalSystem, Administrators and the creator
  owner, and read access to Everyone and the anonymous account
  ([Named Pipe Security and Access Rights](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights),
  read 2026-12-03). The same page says a client's `CreateFile`/`CallNamedPipe` open is access-checked
  against the DACL, and that remote and other-session clients are kept out by a logon SID in the DACL.
  The page does not say whether a same-user process (non-elevated, default owner) can open the pipe for
  read-write under the default DACL. That depends on what "creator owner" resolves to for the server's
  token; it is unverified and must be tested on Windows. The safe design is an explicit DACL that grants
  only the current user SID (plus SYSTEM and Administrators as needed), set at creation time, and a test
  that another local account is refused.
- **Windows behaviour.** Named pipes are the native local IPC. Clients open the pipe with `CreateFileW`;
  the server uses `CreateNamedPipeW`, `ConnectNamedPipe`, overlapped or blocking I/O. A pipe name
  (`\\.\pipe\studyfrog-<user>-control`) is not a file and is not in `run/`; discovery would go through
  `run/control.json`, which would need a new `pipe` field. No firewall involvement.
- **Linux behaviour.** Unchanged if Linux keeps Unix sockets (see the decision). If Linux also moves,
  named pipes do not exist there and a second transport is needed anyway, so the option gives no single
  code path.
- **Code cost.** A raw implementation needs about 200 to 300 lines: create with explicit security
  descriptor (`ConvertStringSecurityDescriptorToSecurityDescriptorW` or a hand-built DACL), first and
  subsequent instances, connect/disconnect loop, handle wrapping into `Read + Write`, and error mapping.
  All of it is `unsafe`. A safe wrapper crate would move this out of the workspace but add its own code
  to audit.
- **Test cost.** Windows-only tests (the pipe does not exist elsewhere): owner-only connect, a second
  local account refused (needs a second test account, which CI runners may not provide), stale pipe after
  crash, instance-in-use detection. Each is harder to run on a developer Linux box.
- **Dependency cost (P10).** Option 1: `windows` crate (already in the lock file as a transitive
  dependency, so no new download, but it becomes a direct dependency and brings a large feature set).
  Option 2: `interprocess` (local sockets over named pipes on Windows and Unix domain sockets on Unix;
  version 2.4.x is the current line per the crate's docs, read by search snippet 2026-12-03). It would
  give a single "local socket" API on both platforms, but its DACL control is not confirmed, and it adds
  a transitive tree. Option 3: `tokio` named pipes (`ServerOptions`), which would pull in the async runtime
  for a synchronous line protocol; rejected on P10.
  Source: [interprocess on docs.rs](https://docs.rs/crate/interprocess/2.4.2/source/README.md) (search
  result, 2026-12-03; not fetched in full).

### (b) Loopback TCP with a bearer token

- **Security model.** The listener binds `127.0.0.1` only. Any local user or process can open a TCP
  connection to a loopback port; the server cannot tell the caller's identity. The token is the access
  control. It must be (1) random (`getrandom`, 32 bytes, as `ephemeral_token` does), (2) sent before any
  command (a first line `{"auth": "<token>"}` or a handshake), (3) compared in constant time
  (`token_matches`), (4) stored in a file that only the user can read. Browsers cannot speak this line
  protocol over raw TCP, and a browser page cannot set an `Authorization` header on a raw socket, so
  DNS rebinding and cross-origin page attacks have no path to it unless the protocol is later exposed as
  HTTP (then `Host`/`Origin` checks as in `mcp_http.rs` apply).
- **Windows behaviour.** `std::net::TcpListener::bind("127.0.0.1:0")` needs no `unsafe`. Winsock is
  initialised by std. The token file is the weak point: `std` on Windows can set only the read-only flag,
  so "only the user" depends on the NTFS ACL of the file. Under `%APPDATA%` (or the app home) the profile
  ACL normally grants only the owner, SYSTEM and Administrators, but std does not check or enforce it.
  An owner-only ACL would need `icacls` or the Win32 security API (both outside std; the `icacls` path
  needs no `unsafe`, the API path does). Firewall: Project Zero's write-up says Windows Defender Firewall
  prompts for an unknown application that listens on a wildcard address, and that normal applications
  get a loopback permit filter, so a 127.0.0.1-only listener is expected not to prompt
  ([Understanding network access for Windows apps](https://projectzero.google/2021/08/understanding-network-access-windows-app.html),
  read 2026-12-03). This is inferred, not tested: the firewall prompt must be checked on a clean Windows
  11 profile before release.
- **Linux behaviour.** Works the same way. The token file is 0600 under the 0700 app home; the kernel
  check that the Unix socket gives (only the same user can open it) is replaced by the token check.
  Linux users must find the port, which `run/control.json` (ephemeral port written there) provides, and
  read the token file. `studyfrog ctl --socket PATH` would have to accept `host:port` or a path to a port
  file; its flags and output stay the same.
- **Code cost.** A new `control_tcp` module about 150 lines: bind, port file, token make and store,
  handshake check, the per-connection serve (reuse `serve_connection`, which already takes a reader and a
  shared writer). The token helpers live in `studyfrog-net`; `studyfrog-ui` does not depend on it, so
  either the ui crate gains a dependency on `studyfrog-net` (check P8 direction) or the ~40 lines of
  token code move to a shared crate. Script sockets: each run needs its own port and token, passed to the
  script as `STUDYFROG_SOCKET` (format changes from a path to `host:port` plus a token env var). The
  Python client and `install-client` change with it (about 30 lines).
- **Test cost.** One test body runs on Windows, macOS and Linux (`std::net` is the same on all three):
  connect with the right token, refuse without a token, refuse a wrong token, refuse a non-loopback bind
  (`loopback_addr`), refuse a second instance on the same port file, stale port file replaced, script
  socket proxy refusal by policy. The firewall prompt is a manual check on Windows only.
- **Dependency cost (P10).** None new: `getrandom` and `std::net` are already used. Building it in-house
  fits P10 exactly: the protocol is one line per request and the MCP code already has the token pattern.

## Decision (proposed)

**Windows uses option (b): loopback TCP on 127.0.0.1 with a bearer token, implemented in-house with
`std::net` and the existing `getrandom` token pattern. Linux and macOS keep Unix domain sockets for now,
behind one platform module with the same request and answer handling above it.**

Reasons:

1. **No `unsafe`.** Named pipes with an explicit DACL need Win32 FFI in every case, which P9 forbids
   without an ADR. Loopback TCP needs none.
2. **One security model already proven in this repository.** The MCP HTTP server uses 127.0.0.1, the
   token, and constant-time comparison. Reusing it means one reviewed pattern instead of two.
3. **No change for Linux users.** The Unix socket works today and is tested. Moving Linux to TCP would
   replace a kernel-checked owner-only socket with a token file, change `studyfrog ctl`'s socket
   discovery, and change the script socket contract (`STUDYFROG_SOCKET`) for no gain on Linux. That is
   a regression risk for no user-visible benefit.
4. **Cost is small.** About 150 lines plus the script-socket contract change, no new dependency.

Why not a single transport now: the single-path option (TCP on all platforms) is attractive for test
surface (one test body), but it changes the Linux contract and the script socket format at the same time
as adding Windows. It is recorded below as the option to revisit once the Windows transport has shipped
and its tests run in CI.

## What would change the decision

- Tests show a same-user, non-elevated process cannot connect to a named pipe that has an owner-only
  DACL, and a second-account test is impossible in CI, so the named pipe cannot be verified. (This does
  not weaken (b); it only removes an option.)
- The workspace lifts `unsafe_code` for one crate by an accepted ADR, or a safe, maintained crate for
  named pipes with explicit DACL control exists and is small. Then named pipes become a fair option, and
  their kernel-checked identity may be worth more than the token.
- The firewall test on a clean Windows 11 profile shows a prompt for a 127.0.0.1-only listener. Then the
  listener must be made to avoid the prompt (for example with a port that is already allowed by a
  rule the installer creates, or by a note in the setup guide) before (b) can ship.
- The token file cannot be given an owner-only ACL without `unsafe` or an external tool. Then the token
  must come from the OS keychain or a per-login secret, which changes the design.

## Sources

Read 2026-12-03 unless noted:

- [Named Pipe Security and Access Rights (Microsoft Learn)](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights): fetched. Default DACL, access checks on server and client open, logon SID for remote and session isolation.
- [UnixListener, std::os::windows::net (Rust docs)](https://doc.rust-lang.org/std/os/windows/net/struct.UnixListener.html): fetched. Nightly-only, feature `windows_unix_domain_sockets`, Windows 10 build 17063 or later, tracking issue #150487.
- [Understanding network access for Windows apps (Project Zero, 2021-08)](https://projectzero.google/2021/08/understanding-network-access-windows-app.html): fetched. Wildcard-address prompt, loopback permit filter.
- [CreateNamedPipeW (Microsoft Learn)](https://learn.microsoft.com/windows/win32/api/namedpipeapi/nf-namedpipeapi-createnamedpipew): search result only, not fetched.
- [interprocess crate README (docs.rs, 2.4.2)](https://docs.rs/crate/interprocess/2.4.2/source/README.md): search result only, not fetched. Local sockets over named pipes on Windows.
- [Tokio named pipe source (docs.rs)](https://docs.rs/tokio/1.52.3/src/tokio/net/windows/named_pipe.rs.html): search result only, not fetched.
- [rust-lang/rust PR 147335 (Windows AF_UNIX parity)](https://github.com/rust-lang/rust/pull/147335): search result only; merge status not confirmed.

Repository files read are listed under Context.

## Open questions for the owner

1. Is loopback TCP with a token acceptable as the Windows control transport, given that any local
   process can open the port and only the token stops it? (The MCP server already accepts this model.)
2. Should the token be stored in `secrets.toml` (as the MCP token is, under `[keys]`) or in a per-run
   file in `run/` (owner-only, removed at exit)? The MCP model is `secrets.toml`; the control token is
   short-lived per instance, so a file in `run/` may fit better. Decide and record in the ADR.
3. Is one transport for every platform a goal of its own, or only a means to Windows support? If the
   former, the decision above becomes "TCP on all three, with a migration step for Linux scripts".
4. Who approves lifting `unsafe_code` for a named-pipe crate, if that is ever wanted? (P9 says an ADR.)
5. Should `studyfrog-ui` take a dependency on `studyfrog-net` (for the token helpers) or should they move
   to a shared crate? This is a P8 layering call.

## Acceptance tests that would prove the decision

Each is a test that must pass on Windows, macOS and Linux unless marked otherwise:

1. **Same answers.** For a fixture of requests (`state`, `help`, `logs --follow` start, an unknown
   command, a destructive command under read-only policy), the answer lines from the TCP transport equal
   the answer lines from the Unix transport on Linux, byte for byte (same request fixture, EPIC-090 AC 1).
2. **Token required.** A connection without the token, with a wrong token, and with a token of the wrong
   length gets a refusal and no command runs (answer `ok:false`, then the server closes).
3. **Loopback only.** `loopback_addr("0.0.0.0:0")` and a non-loopback address are refused; the bound
   address of the listener is `127.0.0.1`.
4. **Owner-only token file (Windows).** After creating the token file, its ACL grants no access to a
   second local account (test on Windows only; uses `icacls /verify` or a Win32 ACL read in a test
   helper, not part of the shipped binary).
5. **Stale port file.** A `control.json` whose port answers nothing is replaced; one whose port answers
   a live instance is left alone and `bind` fails with "another StudyFrog instance is serving".
6. **Script run isolation.** A script socket refuses a request that its policy forbids, and proxies an
   allowed request to the instance (the existing `proxy_client` behaviour), on each platform.
7. **`studyfrog ctl` unchanged.** `ctl --socket PATH <cmd>` and `ctl <cmd>` keep their flags and exit
   codes (0 success, 1 refused, 2 error), and print the same JSON lines.
8. **Firewall (manual, Windows 11 clean profile).** Starting the instance with the default configuration
   shows no firewall prompt; record the result in the ADR. If a prompt appears, the decision is revisited.
9. **No `unsafe` added.** `cargo clippy` with the workspace lints passes unchanged (P9), and the file
   count and line limits of P6 hold.
