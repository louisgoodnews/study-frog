# DEC-0068: `app run` is the control daemon, and a signal crate is accepted

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** owner, from the research result of AGT-114 (GAP-008)
- **Items affected:** GAP-008
- **ADR:** none

## Question

`studyfrog-cli`'s `app greet` is unreachable: the app does not depend on the CLI crate, and the CLI has no binary.
The window already runs its own loop. A headless loop already exists as `studyfrog --control-stdio --daemon`, but it
has no quit request and no signal handling. Options: (A) name the daemon `app run` and add a clean quit, (B) a thin
wrapper in `studyfrog-app` that hands argv to the CLI, (C) change nothing.

## Decision

Take option A. The existing daemon is the headless run loop and is named `app run`. Add a quit control request that sends
`Job::Quit`, and a clean stop on SIGINT and SIGTERM. A signal crate (such as `signal-hook`) is accepted for the signal
handling. It needs a P10 note in the item, comparing it with a hand-written handler, which is not possible without `unsafe`.

## Consequences

- `control_stdio.rs` (201 lines) and `control_words.rs` (249 lines) are on the shrinking baseline. Shrink them first, and put
  new code in new files, such as `control_stop.rs`.
- The `studyfrog-cli` crate is not changed by this decision.
- Option B (the DEC-0023 end state) stays open as a later question, since it reverses the layer direction.
