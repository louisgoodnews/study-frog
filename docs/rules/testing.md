# Testing rules

## What must be tested

- New public behaviour MUST have a test in the same PR. *(review)*
- Every bug fix MUST include a regression test that fails before the fix and passes after it. The bug item links to that test in its `## Resolution` section. *(review)*
- Planning tooling (`scripts/planning/`) MUST have unit tests for its parsing and validation rules. *(CI)*

## Where tests live

- Unit tests live in the module's `tests/` directory, never inline in the source file. See [rust.md](rust.md#modules-and-tests). *(review)*
- Integration tests of the public API live in the crate's root `tests/`. *(review)*
- Runnable examples live in `examples/` and MUST compile under `cargo test`. *(CI)*
- Benchmarks live in `benches/`. *(review)*

## How to run them

- `scripts/check.sh` runs the full local check on Linux. It MUST pass before a PR is opened. *(review)*
- On Windows, `scripts/check.ps1` runs the same steps; its bash scripts run under Git Bash. Its pass is necessary but not sufficient. *(review)*
- The Linux gate runs only in CI. Dispatch it for a pushed feature branch with `scripts/gate-linux.ps1` and record the run ID and head commit (DEC-0044). *(CI)*
- Windows does not compile the `cfg(unix)` code or run the Unix-only tests, so those are covered only by the Linux gate. *(review)*
- Tests MUST NOT depend on network access, wall-clock time, or the order in which they run. *(review)*
- Tests that write files MUST use a temporary directory and clean up after themselves. *(review)*
