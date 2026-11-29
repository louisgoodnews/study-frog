#!/usr/bin/env bash
# Create or sync priority-list.md from docs/issues front-matter. Use --check to verify it is current.
# Usage: scripts/priority-list.sh [--check]
set -euo pipefail
cd "$(dirname "$0")/.."
cargo run -q --manifest-path tools/repo-lint/Cargo.toml -- priority-list docs/issues priority-list.md "$@" \
  && echo "priority-list: ok"
