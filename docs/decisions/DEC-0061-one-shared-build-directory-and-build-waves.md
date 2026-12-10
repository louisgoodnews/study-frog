# DEC-0061: One shared build directory and build waves for the continuous run

- **Status:** accepted
- **Date:** 2026-12-10
- **Decided by:** the coordinator (the session), under the owner's prompt "Execute the continuous development prompt"
  (docs/prompts/deploy-continuously.md).
- **Items affected:** every item worked in this run; the gate scripts/check.sh
- **ADR:** docs/adr/0020-shared-build-directory-and-build-waves.md

## Question

Agents build in separate worktrees. Their concurrent gates share one target directory, so a gate's test binaries can
be overwritten or deleted by another gate, which produced false failures (images tests, stale binaries) in this run.
Which build directory do all agents use, and how are builds scheduled?

## Options

1. **One shared target directory, builds in waves.** All worktrees set `CARGO_TARGET_DIR` to the main checkout's
   `target/`; only one gate runs at a time, in the order the coordinator posts. Cheap on disk; serialises builds.
2. **A target directory per worktree.** No interference; each build starts from zero and needs disk space the machine
   does not have (about 20 to 100 GB per build).
3. **Free-for-all sharing.** Lowest effort; the current failure mode.

## Decision

Option 1: `CARGO_TARGET_DIR=/home/louisgoodnews/Dokumente/study-frog/target`, set in each agent's environment (never
in `.cargo/config.toml`), with builds opened and closed by the coordinator through `WAVE-OPEN` and `WAVE-CLOSE` on the
forum, as docs/agents/CONTRACT.md section 6 requires. `cargo clean` runs between waves when free space is under 30 GB.

## Rationale

The disk cannot hold one build per worktree, and the cargo lock already serialises writes to one target directory.
Waves make the serialisation explicit, so a gate never runs while another one is writing the same artifacts.

## Consequences

- Agents post `READY` with their commit; the coordinator opens one wave at a time.
- An agent whose gate was started outside a wave records that in the forum and waits for the next wave.
- The forum file docs/agents/FORUM.md is created from the template; it is untracked by git.
