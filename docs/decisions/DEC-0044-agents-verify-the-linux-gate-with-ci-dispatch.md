# DEC-0044: Agents verify the Linux gate with a GitHub Actions dispatch run

- **Status:** accepted
- **Date:** 2026-12-07
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the GAP-012 gate runner note (options a to e)
- **Items affected:** GAP-012, GAP-009, scripts/check.ps1, .github/workflows/ci.yml
- **ADR:** none

## Question

The Linux gate (clippy with `-D warnings`, the tests and the AppImage build) cannot run on this Windows machine. GAP-012 is resolved for clippy on Windows, but the Linux gate still needs a Linux environment.

## Decision

1. Agents run `scripts/check.ps1` locally first, as the Windows pre-check.
2. The authoritative Linux gate is a GitHub Actions run of `ci.yml` started with `workflow_dispatch` on the branch being checked (`gh workflow run ci.yml --ref <branch>`), read with `gh run view`.
3. Agents may push feature branches to origin for this purpose. They do not push to `main` without the owner's approval for that push.
4. Results are recorded in the item as the CI run ID and its head commit.

## Consequences

- A green run counts only for the commit it ran on. A later commit needs its own run.
- GitHub API rate limits block polling. Agents wait for the reset rather than poll in a loop.
