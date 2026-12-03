# M15: Platform-agnostic build (Windows, macOS, Linux)

> **Status (2026-12-03):** planned. The gate passes on Linux only. On Windows the first run stops at rustfmt, then
> clippy, on Unix-only code; the work to date is recorded under EPIC-085.

**Goal:** `scripts/check.sh` passes and the application runs on Windows, macOS and Linux from one codebase, with the
same behaviour the user sees on each platform, except where a platform's own convention requires a difference.

**Entry criteria:** 1.4.0 released (tag `v1.4.0`). Work on the Windows gate has started on `claude/project-implementation-f86c19`.

## Epics

- **EPIC-085** Cross-platform build gate and CI: `.gitattributes` line endings, batched rustfmt, `cfg(unix)` gating of
  Unix-only code and tests, a CI matrix over the three platforms.
- **EPIC-086** Platform-neutral control, IPC and process control: the control protocol over a named pipe or loopback
  TCP on Windows, script timeouts that kill the child tree on every platform, a platform file opener.
- **EPIC-087** Platform paths, secret files and permissions: per-platform application home and config, owner-only
  secrets and backups on Windows as well as Unix, vault paths stored with `/`.
- **EPIC-088** Windows and macOS packaging and release: release jobs, smoke checks on each platform, signing decision.

## Order

1. EPIC-085 first: the gate must run on Windows before anything else can be checked there.
2. EPIC-086 and EPIC-087 in parallel once the gate passes; they touch different code.
3. EPIC-088 last: it packages what EPIC-085 to EPIC-087 make work.

## Exit criteria
- `scripts/check.sh` passes on Windows, macOS and Linux on the same commit (CI matrix green on `main`).
- Control, script and private-file behaviour is covered by a test on each platform.
- A Windows and a macOS artifact are produced by the release workflow, with the owner's signing decision recorded.

## Out of scope
- New features. This milestone changes how existing features run on each platform, not what they do.
- Mobile platforms.
