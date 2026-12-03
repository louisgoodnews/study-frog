#!/usr/bin/env bash
# Full local gate: format, lints, tests, file size, layering, no-OOP scan, issues, board.
set -euo pipefail
cd "$(dirname "$0")/.."
export RUST_MIN_STACK=${RUST_MIN_STACK:-16777216}

step() { printf '\n==> %s\n' "$*"; }

# rustfmt in batches: `cargo fmt --all` overflows the Windows command-line limit (os error 206) on this repo.
step "cargo fmt --check";            git ls-files -co --exclude-standard -z '*.rs' | grep -zv '^tools/' | xargs -0 -n 80 rustfmt --edition 2024 --check
TOOL=tools/repo-lint/Cargo.toml
step "repo-lint fmt + clippy";       cargo fmt --manifest-path $TOOL --check
cargo clippy -q --manifest-path $TOOL -- -D warnings
step "repo-lint tests";              cargo test -q --manifest-path $TOOL
step "cargo clippy -D warnings";     cargo clippy --workspace --all-targets -- -D warnings
step "cargo test";                   cargo test --workspace
step "line count (max 250)";         scripts/linecount.sh 250
step "dependency direction";         scripts/check-deps.sh
step "no inherent impl blocks";      scripts/check-impls.sh
step "issue front-matter";           scripts/check-issues.sh
step "BOARD.md is current + WIP";    scripts/board.sh --check
step "priority-list.md is current";  scripts/priority-list.sh --check

printf '\ncheck: all gates passed\n'
