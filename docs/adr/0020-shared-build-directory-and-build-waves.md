# ADR 0020: Shared build directory and build waves for parallel agents

- **Status:** accepted (see DEC-0061)
- **Date:** 2026-12-10

## Context

Parallel agents work in git worktrees and build the same workspace. A shared target directory avoids one full build
per worktree, but two concurrent builds or gates overwrite each other's test binaries, and the failures look like
product bugs. The machine has about 20 to 100 GB free, so a build per worktree is not possible.

## Decision

All agents of a deployment set `CARGO_TARGET_DIR` to the main checkout's `target/` directory. Builds run only inside a
wave the coordinator opens on the forum (docs/agents/CONTRACT.md section 6). The variable is set in the environment,
never committed to the repository.

## Consequences

- Build time is serialised; the wave order sets the queue.
- No change to the crates, the layering, or `scripts/check.sh`.
- Revisit if the machine gains disk space for per-worktree builds.
