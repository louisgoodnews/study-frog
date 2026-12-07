# DEC-0051: Prefix the standard crate directories with the project name

- **Status:** accepted
- **Date:** 2026-12-07
- **Decided by:** the owner (Louis), in the chat that opened TASK-0341
- **Research:** DEC-0023 (the template's standard crates), `docs/rules/rust.md` "Standard crates"
- **Items affected:** TASK-0341
- **ADR:** none (a directory name, not an architecture change)

## Question

`docs/rules/rust.md` requires the three standard crates at `crates/cli/`, `crates/debugging/` and `crates/logging/`.
Should their directories carry the project prefix, as their package names already do?

## Decision

The directories are `crates/studyfrog-cli/`, `crates/studyfrog-debugging/` and `crates/studyfrog-logging/`. The package
names (`studyfrog-cli`, `studyfrog-debugging`, `studyfrog-logging`) and the crate import names do not change.

The rule becomes: every project's three standard crates live under `crates/` as `<project>-cli/`, `<project>-debugging/`
and `<project>-logging/`, which is the same pattern as the package names.

## Consequences

- DEC-0023 keeps its record of the original paths; this decision supersedes its path wording.
- Closed items and history keep the old paths. Living docs and open items are updated (TASK-0341).
- Docs pages under `docs/src/` are keyed by package name, so they are unchanged.
