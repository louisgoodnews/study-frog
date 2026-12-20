#!/usr/bin/env bash
# Enforce the crate dependency direction from ADR 0001.
# Every studyfrog-* dependency in a crate manifest must be in the allowed list below.
set -euo pipefail
cd "$(dirname "$0")/.."

declare -A allowed=(
  [core]=""
  [config]="core"
  [graph]=""
  [logging]=""
  [debugging]="logging"
  [cli]="logging debugging"
  [md]="core"
  [store]="core md config calendar board"
  [srs]="core"
  [rehearsal]="core srs"
  [slm]="core"
  [agent]="core"
  [pdf]="md"
  [net]="agent"
  [candle]="slm"
  [speech]=""
  [report]="core srs"
  [achieve]="core"
  [board]="core"
  [calendar]="core"
  [ext]=""
  [i18n]=""
  [script]="core"
  [service]="core md config calendar board store srs rehearsal slm achieve report ext agent pdf script logging debugging"
  [ui]="core md config graph store srs rehearsal slm speech report achieve board calendar service ext agent pdf script logging debugging i18n"
  [app]="ui slm candle speech ext agent net logging"
)

status=0
for crate in "${!allowed[@]}"; do
  # The standard crates (docs/rules/rust.md) live in crates/<name>/, the others in crates/studyfrog-<name>/.
  manifest="crates/studyfrog-$crate/Cargo.toml"
  [ -f "crates/$crate/Cargo.toml" ] && manifest="crates/$crate/Cargo.toml"
  [ -f "$manifest" ] || { echo "missing $manifest"; status=1; continue; }
  deps=$(sed -n '/^\[\(dev-\|build-\)\?dependencies\]/,/^\[/p' "$manifest" \
    | grep -oE '^studyfrog-[a-z0-9]+' | sed 's/^studyfrog-//' || true)
  for dep in $deps; do
    case " ${allowed[$crate]} " in
      *" $dep "*) ;;
      *) echo "forbidden dependency: studyfrog-$crate -> studyfrog-$dep"; status=1 ;;
    esac
  done
done
# Example extensions may depend on studyfrog-ext and nothing else from this workspace.
for manifest in examples/*/Cargo.toml; do
  [ -f "$manifest" ] || continue
  deps=$(sed -n '/^\[\(dev-\|build-\)\?dependencies\]/,/^\[/p' "$manifest" \
    | grep -oE '^studyfrog-[a-z0-9]+(-[a-z0-9]+)*' | sed 's/^studyfrog-//' || true)
  for dep in $deps; do
    [ "$dep" = "ext" ] || { echo "forbidden dependency: $manifest -> studyfrog-$dep (examples use studyfrog-ext only)"; status=1; }
  done
done
[ $status -eq 0 ] && echo "check-deps: ok"
exit $status
