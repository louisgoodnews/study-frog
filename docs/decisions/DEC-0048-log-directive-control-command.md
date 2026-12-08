# DEC-0048: A `log` control command changes the log directives of a running instance

- **Status:** accepted (owner approved the direction on 2026-12-07; the implementation follows the design below)
- **Date:** 2026-12-07
- **Decided by:** agent (Claude Code, branch `gap-002-runtime-log-control`), for owner review
- **Research:** `crates/studyfrog-ui/src/control_conn.rs`, `control_cmd.rs`, `control_socket/`, `control_stdio.rs`;
  `crates/logging/src/handle.rs` (DEC-0024)
- **Items affected:** GAP-002
- **ADR:** none

## Question

GAP-002 still needs a way for a developer to send a log directive (for example `studyfrog_ui::app=debug`) to a
running process. DEC-0024 left this part open. Which command and which rules does the control channel use?
A new command and a new rule for who may send it are a new decision, so this DEC proposes them and stops.

## What exists

- The control socket (`control_socket/`) is the only IPC path. Unix: a socket file in `run/` with mode 0600
  inside a 0700 directory. Windows: a loopback port, with a token that the first line must match
  (`control_socket/serve.rs`). `run/control.json` publishes the endpoint for `studyfrog ctl`.
- `control_conn::answer` serves `logs` and `subscribe` on the connection thread. Every other request is sent as a
  `Job` to the owner of the model, which answers on a channel.
- A script's own socket runs under a `ControlPolicy` (`ConnCtx::scope`). Scripts are therefore already
  restricted by policy, and the instance's socket is not.
- The logging crate holds the live rules behind `LogHandle` (`Guard::handle`, `set_directives`). `Guard` is
  created in `crates/studyfrog-app/src/main.rs` (`start_logging`), and the UI crate does not receive it.

## Proposed design

1. **A new command `log`**, added to `Command` in `control_cmd.rs` with the parse arm in `control_parse`:
   - `log set <directives>`: replaces the rules; the answer is the rules now in force, or the parse error.
   - `log show`: returns the rules now in force (`current_rules`).
   Directives use the syntax `log parse` already checks, so the check and the change share one parser.
2. **Served on the connection thread, like `logs`**, not through the model owner's `Job` queue. The
   handle is `Clone` and lock-based, so a change does not need the UI frame loop, and the command still works
   when the window is busy or headless.
3. **The handle reaches the control context.** `start_logging` in the app passes `Guard::handle()` to the UI's
   `ConnCtx` (new field `log: Option<LogHandle>`). Without a handle (for example, logging not started), the
   command answers with an error.
4. **Auth:** the socket's existing token and file permissions are the only gate for the instance's own socket.
   A script's socket (`ConnCtx::scope` set) gets **no** `log` access unless its policy names it. This keeps the
   change to a process-wide setting out of scripted sessions.
5. **Not persisted.** A change lasts until the next restart, which matches the reason for the gap (diagnose now,
   then return to the saved settings).

## Options considered

1. **Route `log` through the model owner (`Job::Run`).** Consistent with most commands, but it ties log control
   to the UI frame loop and fails when the window is stuck, which is when a developer needs it.
2. **Serve `log` on the connection thread (chosen).** Same pattern as `logs`; needs the handle in `ConnCtx`.
3. **A second socket or endpoint just for logging.** Rejected: the brief and DEC-0024 say to reuse the control
   socket, and a second IPC path doubles the auth surface.

## Open questions for the owner

- **Scripts:** should a script's socket be denied `log` (proposed), or may a policy grant it?
- **Other instances:** should `log set` also apply to a `--control-stdio` session? (Proposed: yes, the same
  `ConnCtx` path serves both.)
- **Persistence:** is "until restart" enough, or should the app save the last directive in config?

## Decision

Accepted by the owner on 2026-12-07. The design above is implemented as written, with the proposed
answers to the open questions: a script's socket gets no `log` access, `log set` also applies to a `--control-stdio`
instance, and the directives last until the next restart (not persisted).

## Consequences

- If accepted: `Command::Log`, a `log` parse arm, a `ConnCtx::log` field, the handle passed from
  `studyfrog-app`, and tests in the same crates as `logs` (each file kept under 150 lines).
- `studyfrog-app` does not build on Windows (GAP-012), so the app change needs the Linux gate.
