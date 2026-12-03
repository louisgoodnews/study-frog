# DEC-0023: Adopt the template's standard crates

- **Status:** accepted
- **Date:** 2026-12-03
- **Decided by:** owner
- **Research:** the template's DEC-002 (logging stack), DEC-003 (CLI parser) and DEC-004 (debugging
  approach) in agentic-starter-for-rust, summarised below; comparison with `studyfrog-log` and
  `studyfrog-debug` in the merge session
- **Items affected:** TASK-0322, EPIC-071, GAP-001 to GAP-008
- **ADR:** none

## Question

`docs/rules/rust.md` requires three standard crates, `crates/cli`, `crates/logging` and
`crates/debugging`. StudyFrog had its own `studyfrog-log` and `studyfrog-debug`, written without
external crates (EPIC-071, build vs buy), and no command-line crate. Which crates fill the three places?

## Options

1. **Grow StudyFrog's own crates.** Move them to the standard paths and add the missing parts
   (structured fields to JSON, spans, rotation by time, per-file and per-module scopes, redaction,
   crash reports, snapshots, health checks) and a CLI, without `tracing` or `clap`. Cost: most of the
   template's work done again.
2. **Adopt the template's crates.** Rename them `studyfrog-cli`, `studyfrog-logging` and
   `studyfrog-debugging`, move the callers over, and delete the old crates. Cost: five external
   crates, and EPIC-071's no-dependency choice is reversed.
3. **Plan only.** Change nothing now.

## Decision

Option 2, chosen by the owner. StudyFrog's scope timers, soft checks, value dumps and counters move
into `studyfrog-debugging`, so no caller loses a helper.

## Rationale

The template's crates already meet most of the standard-crate requirements and are tested. Its
research for the three dependency choices still applies:

- **Logging on `tracing`** (`tracing` 0.1, `tracing-subscriber` 0.3, `tracing-appender` 0.2): a
  `Filter` sees each event's file and module path, which the per-file and per-module scopes need;
  spans, structured fields, a non-blocking writer and time-based rolling come with it. `log` with
  `env_logger` has no spans or per-event filter hook; `slog` is largely superseded.
- **CLI on `clap` 4 with `derive`, plus `clap_complete`**: help and completions come from the command
  definitions and cannot drift from them. `lexopt` would need both written by hand.
- **Debugging on the standard library only**: `std::panic::set_hook` and `Backtrace::force_capture`
  cover crash reports; coloured traces do not clear the dependency rule.

## Consequences

- `crates/logging`, `crates/debugging` and `crates/cli` replace `crates/studyfrog-log` and
  `crates/studyfrog-debug`. `studyfrog-service` and `studyfrog-ui` log through `studyfrog-logging`
  (the `tracing` macros it re-exports) and use `studyfrog-debugging` for their helpers.
- Without an installed subscriber, `tracing` drops events, while `studyfrog-log` printed to stderr by
  default. The app now calls `studyfrog_logging::init` at start-up, reading `STUDYFROG_LOG`.
- The template's gaps GAP-001 to GAP-008 (size rotation, runtime level changes, config from file and
  flags, spans, timing as span, crash-report content, redaction by name, app run loop) come along.
- Making the app binary a thin wrapper over `studyfrog-cli` is not done yet (GAP-008).
