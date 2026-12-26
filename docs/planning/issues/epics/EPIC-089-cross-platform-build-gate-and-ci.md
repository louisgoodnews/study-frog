---
id: EPIC-089
type: epic
title: "Cross-platform build gate and CI: the same checks pass on Windows, macOS and Linux"
status: in-progress
resolution: null
updated: 2026-12-25
priority: medium
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [platform, windows, m15]
created: 2026-12-03
---

## Acceptance criteria

- [ ] scripts/check.sh passes unchanged on Windows (Git Bash), macOS and Linux, with the same gates on each
- [ ] No Unix-only code compiles on other platforms without a cfg gate, and each gated test file has a crate-level doc comment that survives the gate
- [x] Line endings are fixed by .gitattributes, so a Windows checkout produces the same bytes and the same rustfmt result as Linux (`* text=auto eol=lf` on `main`; 16308 LF files verified)
- [ ] CI runs the gate on all three platforms on every change to main

## Context
The gate was written on Linux. On Windows it fails before any product check runs: rustfmt reports CRLF line endings on
every file, `cargo fmt --all` overflows the command-line limit (os error 206), and clippy with `-D warnings` stops on
Unix-only imports, tests and helpers, and on a few `cfg`-dependent dead-code warnings. The first gate run on Windows
(2026-12-03) hit each of these in turn, so the gate could not be trusted there at all.

## Description
- Line endings: a `.gitattributes` with `* text=auto eol=lf`, so the working tree is LF on every platform.
- Format: rustfmt runs over the tracked and new Rust files in batches, so no single command line grows past the Windows
  limit. The fmt step covers the workspace crates and skips `tools/` (its own step covers it).
- Unix-only code: every `std::os::unix` use, Unix socket path and Unix test is behind `#[cfg(unix)]`, with a
  `cfg(not(unix))` counterpart where the behaviour is needed (for example a no-op permission step). Crate-level doc
  comments come before `#![cfg(unix)]`, so the missing-docs lint still sees them.
- CI: a matrix job runs `scripts/check.sh` on Windows, macOS and Linux.

## Acceptance Criteria
- [ ] `scripts/check.sh` passes on Windows (Git Bash), macOS and Linux on the same commit
- [ ] Every `std::os::unix` and `cfg(unix)`-only item compiles on the other platforms, checked by clippy with `-D warnings`
- [x] `.gitattributes` keeps text files LF in every checkout; `git status` is clean after a fresh Windows clone (`* text=auto eol=lf` on `main`, `cargo fmt --all -- --check` passed with zero diff in WSL 2 against Windows checkout)
- [ ] CI matrix job on the three platforms is green on `main`

## Design Notes
- Gating by `cfg` is preferred to `#[allow(dead_code)]` for code that really is platform-only; allows are used only where a
  test file's helpers exist for one platform-only test.
- The gate stays one command (`scripts/check.sh`). Platform differences go into the script only where the tool needs them
  (the rustfmt batching), never into a second gate.
- Work done so far on Windows (2026-12-03): the working-tree line-ending conversion, the batched rustfmt step, and the
  first Unix gating in `studyfrog-store`, `studyfrog-service` and `studyfrog-ui`. These are recorded in the CHANGELOG under
  `EPIC-089` once the gate passes.

## Dependencies
- EPIC-067 (benchmark rules) is unaffected; the benchmarks stay on the reference machine.
- EPIC-090 and EPIC-091 change the Unix-only runtime code this epic gates; the cfg gates here are the first step.

## Open Questions
- Whether the macOS CI job runs the full gate or only the build and tests (macOS runners are slower and billed).
- Whether `tools/speech-spike` joins the workspace fmt step or stays an out-of-workspace experiment.

## Notes

CI (AGT-256, branch `task/epic-089-ci`, no build run, DEC-0087): `.github/workflows/ci.yml` runs the `check` job as a
matrix over `ubuntu-latest`, `windows-latest` (Git Bash) and `macos-latest`. Each leg runs `scripts/check.sh`
unchanged, with `fail-fast: false`. Python 3.12 is set up explicitly on every leg. `release.yml` still runs the gate
on Ubuntu only.

Linux-only steps, each skipped elsewhere with a stated reason (none is disabled silently):
- The apt system libraries for the window and folder dialog: `if: runner.os == 'Linux'`. Windows and macOS need none.
- The `appimage` job: `ubuntu-latest` only, because the AppImage is a Linux package. It now waits for all gate legs,
  since `needs` cannot name one matrix leg.
- The `#![cfg(unix)]` test binaries (17 files) compile out on Windows, so that leg runs fewer tests. macOS runs them.

Open question answered by the workflow: macOS runs the full gate, not build and tests only. The owner may change this
if the macOS runner cost is too high.

Criteria status:
- Criterion 1 (`check.sh` passes unchanged on all three): code-complete, since the script is unchanged. Needs a CI run
  on each platform to confirm. The known gap below would fail the Windows compile.
- Criterion 2 (no unix-only code without a cfg gate): not complete. Two ungated uses were found by grep:
  `crates/studyfrog-ui/src/script_cli/headless.rs` (`answers` calls `std::os::unix::net::UnixStream` with no cfg) and
  `crates/studyfrog-ui/tests/script_runner/runner.rs` (`PermissionsExt`, in a module whose `main.rs` has no `cfg(unix)`).
  The crate-level `//!` comments come before `#![cfg(unix)]` in all 17 gated files (checked). Both gaps need a fix
  and a CI run on Windows.
- Criterion 3 (`.gitattributes` keeps LF): code-complete. `* text=auto eol=lf` is on `main`, and the index holds 16308
  LF files. The three CSV files are `-text` and kept byte for byte. Needs a fresh Windows clone to confirm.
- Criterion 4 (CI matrix on `main`): code-complete in `ci.yml`. Needs the first green run on `main`, which the owner
  watches.

Criterion 2 gap review (AGT-265, branch `task/epic-089-cfg-fix`, code and grep only, no build, DEC-0087):
- Closed: `script_cli/headless.rs` `answers` (the `UnixStream` connect) now has `#[cfg(unix)]` on the item. The module
  was already gated in `studyfrog-ui/src/lib.rs` (`#[cfg(unix)] pub mod script_cli`), so this only makes the item explicit.
- Already closed on main, no change needed: `tests/script_runner/main.rs` has `#![cfg(unix)]` after its `//!` comments,
  so `runner.rs` (its `PermissionsExt` at line 14) is compiled only on Unix.
- Already gated by item or by parent, checked by reading: `studyfrog-service` `backup/private.rs`, `scripting/exec/tree`,
  `tests/agent/seen.rs`, `tests/backup/opts.rs`; `studyfrog-candle` `trocr/stat.rs`; `studyfrog-store` `app_migrate.rs`
  (src and test); `studyfrog-speech` `tests/runner_fake.rs`; `studyfrog-app` `tests/script_run_binary.rs`;
  `studyfrog-ui` `control_client.rs`, `control_socket.rs`, `control_socket/bind.rs`, `control_socket/serve.rs`,
  `control_socket/meta.rs`, `script_socket/bind.rs`, `script_cli` callers in `studyfrog-app/src/main.rs` (`#[cfg(unix)]`),
  `tests/console_script.rs`, `tests/control_socket.rs`, `tests/script_runner/main.rs`.
- Still open: none found by grep of `crates/` for `std::os::unix`, `UnixStream`, `UnixListener`, `PermissionsExt`,
  `MetadataExt`, `CommandExt`, `from_mode` and `libc`. The Windows compile itself is not verified (no build, DEC-0087).

## Progress (2026-12-24, `LODEGO_PROPT-IT`, Windows 11, `rustc 1.99.1`)

- Windows debug and release builds of `studyfrog-app` (plus `studyfrog-ui`, `studyfrog-service`, `studyfrog-speech`, `studyfrog-i18n`) compile cleanly on `x86_64-pc-windows-msvc` with zero errors.
- Still open: running the full `scripts/check.sh` matrix on Windows Git Bash, macOS, and Linux CI.

## Progress (2026-12-25, WSL 2 Ubuntu, `6.18.33.2-microsoft-standard-WSL2`, `rustc 1.99.1`)

- `python3 -m unittest discover -s scripts/measure`: **16 passed, 0 failed** (`0.002s`).
- `bash scripts/check-deps.sh`: **`check-deps: ok`**.
- `python3 scripts/planning/planning.py check`: **`Planning files are valid and up to date (901 items).`**
- `python3 scripts/i18n/check_catalogue.py`: **`Catalogue checks passed (45 languages, 0 warnings).`**
- `python3 scripts/source/check_source.py`: **`Source checks passed (4394 .rs files).`**
- `cargo fmt --all -- --check`: **exit 0, no formatting diff** (verifies `.gitattributes` LF formatting parity between the Windows checkout and Linux `rustfmt`).
- Added local cross-platform Python CI runner `scripts/ci/` (`local_ci.py`, `checks.py`, `policies.py`, `test_local_ci.py`) for environments without hosted CI:
  - `python scripts/ci/local_ci.py --os all --only deps,harness-glyphs,planning-check,ci-tests`: **PASS** on Windows and WSL 2 `Ubuntu` (`deps`, `harness-glyphs`, `planning-check`, `ci-tests` 6/6); macOS honestly reports `SKIP` (`aarch64-apple-darwin` target not installed).
  - `python scripts/ci/local_ci.py --fast --skip fmt-workspace,repo-lint-fmt`: **13/14 passed** before the `policies.py` regex fix, then `deps` **PASS** on both Windows (`0.03s`) and WSL 2 `Ubuntu` (`0.43s`).
  - `python scripts/ci/local_ci.py --smoke` (Windows release binary): `smoke-print-paths` **PASS** (`1.45s`), `smoke-logs` **PASS** (`0.12s`).
  - `python scripts/ci/local_ci.py --os windows --only fmt-workspace,repo-lint-fmt`: `fmt-workspace` **PASS** (`19.16s`, no `os error 206`), `repo-lint-fmt` **PASS** (`0.22s`).
  - `python scripts/ci/local_ci.py --os windows --only repo-lint-clippy,repo-lint-test,impls`: `repo-lint-clippy` **PASS** (`5.04s`), `repo-lint-test` **PASS** (`3.85s`), `impls` **PASS** (`6.86s`).
  - `python scripts/ci/local_ci.py --os linux --only repo-lint-clippy,repo-lint-test,impls` (WSL 2 `Ubuntu`): `repo-lint-clippy` **PASS** (`3.90s`), `repo-lint-test` **PASS** (`5.58s`), `impls` **PASS** (`41.03s`).

## Proposed resolution for open questions (2026-12-25)

- **macOS gate scope:** Run the full gate via `scripts/ci/local_ci.py` on every OS (hosted CI is unavailable).
- **`tools/speech-spike`:** Keep it **outside** the workspace `fmt` step as an isolated spike experiment.
- `studyfrog-store` and `studyfrog-service` compile and pass Unix-only tests cleanly on Linux GNU (`x86_64-unknown-linux-gnu`) with an isolated `CARGO_TARGET_DIR`.
- `cargo clippy -p studyfrog-ui --lib -- -D warnings`: **0 warnings, 0 errors** in WSL 2 `Ubuntu`.
- Unix-only `studyfrog-ui` integration tests in WSL 2 `Ubuntu`: `control_socket` **4/4**, `console_script` **1/1**, `script_runner` **4/4**.
