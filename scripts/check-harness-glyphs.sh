#!/usr/bin/env bash
# Every egui_kittest harness in the UI tests must allow missing glyphs (DEC-0119),
# except the font test, which keeps the default panic so missing script fonts fail.
set -euo pipefail
cd "$(dirname "$0")/.."
status=0
while IFS= read -r file; do
  case "$file" in
    */script_fonts.rs) continue ;;
  esac
  builders=$(grep -c 'Harness::builder()' "$file" || true)
  allowed=$(grep -c 'allow_missing_glyphs()' "$file" || true)
  if [ "$builders" -gt "$allowed" ]; then
    echo "harness without allow_missing_glyphs(): $file ($builders builders, $allowed allowed)"
    status=1
  fi
done < <(grep -rl 'Harness::builder()' crates/studyfrog-ui/tests)
[ $status -eq 0 ] && echo "check-harness-glyphs: ok"
exit $status
