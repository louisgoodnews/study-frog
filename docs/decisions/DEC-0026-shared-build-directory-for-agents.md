# DEC-0026: Shared build directory for agent deployments

- **Status:** accepted
- **Date:** 2026-12-04
- **Decided by:** the owner, recorded by the coordinator
- **Research:** none; the owner chose the path directly
- **Items affected:** BUG-0064, EPIC-086 (the first deployment)
- **ADR:** none

## Question

[CONTRACT.md section 6](../agents/CONTRACT.md#6-shared-build-and-build-waves) requires one shared build
directory for all worktrees of a deployment. The template does not choose the path. Which path?

## Decision

`C:/Users/LouisGoodnews/cargo-target-studyfrog`

Every agent of this deployment builds with it:

```sh
export CARGO_TARGET_DIR="C:/Users/LouisGoodnews/cargo-target-studyfrog"
```

The variable is set in the environment each agent runs in. It is not committed as a
`.cargo/config.toml` entry, because relative paths in that file resolve differently in each worktree.
`scripts/check.ps1` uses this path only when `CARGO_TARGET_DIR` is not already set.

## Consequences

- All worktrees share one build cache, so a deployment compiles the workspace once.
- Builds from different worktrees write to the same target directory, so they must run in waves
  (contract section 6). Parallel builds would contend for the cache lock.
- The path is Windows-specific. A deployment on another machine records its own decision.
