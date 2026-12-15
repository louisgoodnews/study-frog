# DEC-0071: Keep the current app shape; the app binary is not a thin wrapper over the CLI

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** owner
- **Items affected:** GAP-008, DEC-0023, DEC-0068
- **ADR:** none

## Question

DEC-0068 took option A: `studyfrog app run` names the existing control daemon. It left option B open: a thin wrapper
in `studyfrog-app` that hands its arguments to `studyfrog-cli`, the end state DEC-0023 describes. Option B reverses the
layer direction (the app would depend on the CLI crate), so it needs its own decision. Keep the current shape, or take B?

## Options

1. **Keep the current shape (option A).** `studyfrog-app` keeps its own dispatch. `app run` is the control daemon, and
   `studyfrog-cli` stays a separate crate that the app does not depend on.
2. **Thin wrapper (option B).** `studyfrog-app` depends on `studyfrog-cli` and hands argv to it.

## Decision

Option 1, chosen by the owner. The app keeps its current shape. Option B is not taken, and this closes the DEC-0023
follow-up that asked for it.

## Consequences

- The layer direction stays as it is; `studyfrog-app` does not depend on `studyfrog-cli`.
- DEC-0023's crate adoption stands unchanged (option 2 there, already done).
- GAP-008 no longer carries option B as open. A new CLI-wrapper item is needed only if the owner reopens this decision.
