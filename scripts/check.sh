#!/usr/bin/env bash
# Full local gate: format, lints, tests, file size, layering, no-OOP scan, planning.
set -euo pipefail
cd "$(dirname "$0")/.."
export RUST_MIN_STACK=${RUST_MIN_STACK:-16777216}
# python3 is a Store stub on some Windows machines; use the first interpreter that runs.
# Braces inside ${...} do not parse on macOS's bash 3.2, so the lookup is a function.
find_python() {
  local p
  for p in python3 python; do
    if "$p" -c '' 2>/dev/null; then echo "$p"; return 0; fi
  done
  return 1
}
PY=${PYTHON:-}
[ -n "$PY" ] || PY=$(find_python) || PY=python3

step() { printf '\n==> %s\n' "$*"; }

# `cargo fmt --all` passes every file on one command line, which is too long on Windows (os error 206).
fmt_workspace() {
  local pkgs
  pkgs=$(cargo metadata --no-deps --format-version 1 \
    | "$PY" -c 'import json, sys; [print(p["name"]) for p in json.load(sys.stdin)["packages"]]' | tr -d '\r')
  for pkg in $pkgs; do cargo fmt -p "$pkg" --check; done
}
step "cargo fmt --check";            fmt_workspace
TOOL=tools/repo-lint/Cargo.toml
step "repo-lint fmt + clippy";       cargo fmt --manifest-path $TOOL --check
cargo clippy -q --manifest-path $TOOL -- -D warnings
step "repo-lint tests";              cargo test -q --manifest-path $TOOL
step "cargo clippy -D warnings";     cargo clippy --workspace --all-targets -- -D warnings
step "cargo test";                   cargo test --workspace
step "dependency direction";         scripts/check-deps.sh
step "harness glyph policy";       scripts/check-harness-glyphs.sh
step "no inherent impl blocks";      scripts/check-impls.sh
step "planning items + views";       "$PY" scripts/planning/planning.py check
"$PY" -m unittest discover -s scripts/planning -p 'test_*.py'
step "source: 150 lines, docs, pages"; "$PY" scripts/source/check_source.py
"$PY" -m unittest discover -s scripts/source -p 'test_*.py'
step "i18n: catalogue, plurals, literals"; "$PY" scripts/i18n/check_catalogue.py
"$PY" scripts/i18n/check_plurals.py
"$PY" scripts/i18n/check_literals.py
"$PY" -m unittest discover -s scripts/i18n -p 'test_*.py'
"$PY" -m unittest discover -s scripts/measure -p 'test_*.py'
step "agent forum + scripts";        "$PY" scripts/agents/forum.py lint
"$PY" -m unittest discover -s scripts/agents -p 'test_*.py'

printf '\ncheck: all gates passed\n'
