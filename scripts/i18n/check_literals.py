#!/usr/bin/env python3
"""Ratchet on hard-coded UI strings (TASK-0372, DEC-0052 section 6.2, DEC-0022).

A string literal in a UI call position should come from the catalogue. This script counts them
per file in crates/*/src/**/*.rs with CALL below, and compares with `literal-baseline.txt`:
- a file may not have more literals than its baseline entry; a file without an entry has allowance 0;
- an entry above the current count is stale and fails, so the baseline only goes down;
- `--write` lowers the baseline to the current counts (it never raises an entry). With no
  baseline file yet, the first `--write` records the current counts.

The count is a heuristic: it reads source text and does not parse Rust.

Usage:
    python3 scripts/i18n/check_literals.py           check the ratchet
    python3 scripts/i18n/check_literals.py --write   lower the baseline to the current counts

Standard library only.
"""

from __future__ import annotations

import pathlib
import re
import sys

from catalogue import ROOT

BASELINE = pathlib.Path(__file__).with_name("literal-baseline.txt")
# A UI call whose first argument is a string literal: `.label("x")`, `RichText::new("x")`, ...
CALL = re.compile(r'\.(?:label|button|heading|on_hover_text|hint_text|selectable_label|small)\(\s*"'
                  r'|RichText::new\(\s*"')
HEADER = (
    "# Hard-coded UI literals per file (TASK-0372, DEC-0052 section 6.2). Written by",
    "# scripts/i18n/check_literals.py --write. Never raise an entry; a file may only go down.",
)


def counts(root: pathlib.Path = ROOT) -> dict:
    """Map each `crates/*/src` `.rs` file with UI literals to its number of them."""
    found = {}
    for path in sorted(root.glob("crates/*/src/**/*.rs")):
        hits = len(CALL.findall(path.read_text(encoding="utf-8")))
        if hits:
            found[path.relative_to(root).as_posix()] = hits
    return found


def load(path: pathlib.Path = BASELINE) -> dict:
    """Map each baseline path to its recorded count. A missing file is an empty baseline."""
    if not path.exists():
        return {}
    lines = (line for line in path.read_text(encoding="utf-8").splitlines() if not line.startswith("#"))
    return {file: int(value) for file, value in (line.split("\t") for line in lines if line.strip())}


def problems(current: dict, baseline: dict) -> list:
    """Files above their allowance, and baseline entries above the current count."""
    found = []
    for file, count in sorted(current.items()):
        allowed = baseline.get(file, 0)
        if count > allowed:
            found.append(f"{file}: {count} hard-coded UI literals, baseline allows {allowed}")
    for file, allowed in sorted(baseline.items()):
        if current.get(file, 0) < allowed:
            found.append(f"stale baseline entry {file}: {allowed} recorded, now "
                         f"{current.get(file, 0)}; run check_literals.py --write")
    return found


def lowered(current: dict, baseline: dict) -> dict:
    """The baseline after `--write`: no entry above its old value, and files without one get none."""
    kept = {file: min(count, baseline[file]) for file, count in current.items() if file in baseline}
    return {file: count for file, count in kept.items() if count > 0}


def save(data: dict, path: pathlib.Path = BASELINE) -> None:
    """Write the baseline file: the header, then one `path<TAB>count` line per file."""
    body = [f"{file}\t{count}" for file, count in sorted(data.items())]
    path.write_text("\n".join([*HEADER, *body]) + "\n", encoding="utf-8")


def main(argv: list) -> int:
    current, baseline = counts(), load()
    total = sum(current.values())
    if "--write" in argv:
        new = lowered(current, baseline) if BASELINE.exists() else dict(current)
        save(new)
        print(f"Literal baseline written: {sum(new.values())} literals in {len(new)} files.")
        return 0
    found = problems(current, baseline)
    if found:
        print("Hard-coded UI literal ratchet failed:", file=sys.stderr)
        for text in found:
            print(f"  - {text}", file=sys.stderr)
        return 1
    print(f"Literal ratchet passed: {total} UI literals in {len(current)} files "
          f"(baseline {sum(baseline.values())}).")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
