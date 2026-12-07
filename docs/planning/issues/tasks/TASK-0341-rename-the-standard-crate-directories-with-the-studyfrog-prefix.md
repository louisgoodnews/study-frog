---
id: TASK-0341
type: task
title: "Rename the standard crate directories to studyfrog-cli, studyfrog-debugging and studyfrog-logging"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [Cargo.toml, docs/rules/rust.md, docs/decisions/DEC-0051-prefix-the-standard-crate-directories.md, docs/architecture/README.md, docs/prompts/standard-crates.md, scripts/source/baseline.txt]
commits: [0452e7bf]
pull_requests: []
labels: [rules, crates]
created: 2026-12-07
updated: 2026-12-07
---

# TASK-0341: Rename the standard crate directories to studyfrog-cli, studyfrog-debugging and studyfrog-logging

The three standard crates were in `crates/cli`, `crates/debugging` and `crates/logging`. Their package names were
already `studyfrog-cli`, `studyfrog-debugging` and `studyfrog-logging`, so only the directory names change. The owner
asked for the directories to carry the same prefix. This supersedes the path rule in `docs/rules/rust.md` and DEC-0023
(see DEC-0051).

## Steps

1. Move `crates/cli`, `crates/debugging` and `crates/logging` to `crates/studyfrog-cli`, `crates/studyfrog-debugging` and
   `crates/studyfrog-logging`, keeping history (`git mv`).
2. Update the workspace members and path dependencies in `Cargo.toml`.
3. Update the source-check baseline paths (`scripts/source/baseline.txt`): entries are renamed, never added.
4. Update the living docs: `docs/rules/rust.md`, `docs/architecture/README.md`, `docs/prompts/standard-crates.md`,
   `STATUS.md`, and the path references in open items. Closed history and DEC-0023 keep the old paths.
5. Gate: clippy with `-D warnings`, `cargo test --workspace`, `scripts/check-deps.sh`, `scripts/check-impls.sh`,
   the planning and source checks.

## Notes

- Package names, crate imports (`studyfrog_cli`, `studyfrog_logging`, `studyfrog_debugging`) and the docs pages under
  `docs/src/` are keyed by package name, so they do not change.
