#!/usr/bin/env python3
"""Heuristic rule: no hand-written plural in Rust (TASK-0372, DEC-0052 section 6.3 and 7.4).

Plurals are one message with a selector in the .ftl file, never two strings chosen in Rust. The
rule flags a line in crates/*/src/**/*.rs that
- has an `if` and compares a count-like name (`count`, `total`, `len()`, `num`, `amount`, `size`,
  or a bare `n`) with 0 or 1, and
- has an `else` or `=>` and two string literals on that line or within the next WINDOW lines.
It does not see match arms with literal patterns (`0 => ...`); that is a known gap.

Known hits that are real plurals, reviewed by hand, are listed in `plural-allow.txt` as
`path<TAB>trimmed line`, so the gate passes without rewriting product code (DEC-0022 style). A
new hit fails; an allow entry that no longer matches a hit is stale and fails.

Usage:
    python3 scripts/i18n/check_plurals.py            check the rule
    python3 scripts/i18n/check_plurals.py --list     list every hit with its allow status

Standard library only.
"""

from __future__ import annotations

import pathlib
import re
import sys

from catalogue import ROOT

ALLOW = pathlib.Path(__file__).with_name("plural-allow.txt")
WINDOW = 4
COUNT = re.compile(r"\b(?:\w*(?:count|total|len|num|amount|size)\w*|n)\b(?:\(\))?\s*"
                   r"(?:==|!=|<=|<|>)\s*[01](?![\w.])")
STRING = re.compile(r'"(?:[^"\\]|\\.)*"')
CHOICE = re.compile(r"\belse\b|=>")


def hits_in(path: pathlib.Path) -> list:
    """`(line number, trimmed line)` for each flagged line of one file."""
    lines = path.read_text(encoding="utf-8").splitlines()
    found = []
    for index, line in enumerate(lines):
        if not (COUNT.search(line) and re.search(r"\bif\b", line)):
            continue
        window = "\n".join(lines[index:index + WINDOW + 1])
        if CHOICE.search(window) and len(STRING.findall(window)) >= 2:
            found.append((index + 1, line.strip()))
    return found


def all_hits(root: pathlib.Path = ROOT) -> list:
    """`(path, line number, trimmed line)` for every flagged line in `crates/*/src`."""
    return [(path.relative_to(root).as_posix(), number, text)
            for path in sorted(root.glob("crates/*/src/**/*.rs"))
            for number, text in hits_in(path)]


def load(path: pathlib.Path = ALLOW) -> set:
    """The allow list as `(path, trimmed line)` pairs. A missing file allows nothing."""
    if not path.exists():
        return set()
    rows = (line.split("\t", 1) for line in path.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.startswith("#"))
    return {(file, text) for file, text in rows}


def main(argv: list) -> int:
    hits, allowed = all_hits(), load()
    keys = {(file, text) for file, _, text in hits}
    if "--list" in argv:
        for file, number, text in hits:
            status = "allowed" if (file, text) in allowed else "NEW"
            print(f"{status}\t{file}:{number}\t{text}")
        return 0
    failures = [f"{file}:{number}: {text}" for file, number, text in hits
                if (file, text) not in allowed]
    failures += [f"stale allow entry {file}: {text}" for file, text in sorted(allowed - keys)]
    if failures:
        print("Hand-written plural rule failed (use one message with a selector):", file=sys.stderr)
        for text in failures:
            print(f"  - {text}", file=sys.stderr)
        return 1
    print(f"Plural rule passed: {len(hits)} hits, all allowed ({len(allowed)} entries).")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
