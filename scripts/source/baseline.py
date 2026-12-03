"""Shrinking baseline for the source checks (DEC-0022).

StudyFrog adopted the 150-line limit, the `///` rule and the `docs/src/` pages with about 700 files
and 8,000 items that broke them. Each of those is listed in `baseline.txt`, one per line:

    lines<TAB><path><TAB><recorded line count>
    doc<TAB><path><TAB><item name>
    page<TAB><path><TAB><item name>

A listed problem is tolerated: a file may not grow past its recorded count, and a listed item may
stay without its comment or page. An entry that no longer matches a problem is stale and fails the
check, so the baseline can only shrink. New files and new items get no entry.

Standard library only.
"""

from __future__ import annotations

import pathlib
import re

BASELINE = pathlib.Path(__file__).with_name("baseline.txt")
LINES = re.compile(r"^(?P<path>[^:]+): (?P<count>\d+) lines, limit is \d+$")
DOC = re.compile(r"^(?P<path>[^:]+):\d+: (?P<name>\w+) has no /// doc comment$")
PAGE = re.compile(r"^(?P<path>[^:]+):\d+: missing docs/src/.*/[a-z]+_(?P<name>\w+)\.md$")


def key_of(problem: str):
    """The baseline key of a problem, and the line count for a size problem."""
    found = LINES.match(problem)
    if found:
        return ("lines", found["path"], ""), int(found["count"])
    found = DOC.match(problem)
    if found:
        return ("doc", found["path"], found["name"]), 0
    found = PAGE.match(problem)
    if found:
        return ("page", found["path"], found["name"]), 0
    return None, 0


def load(path: pathlib.Path = BASELINE) -> dict:
    """Map each baseline key to its recorded line count (0 for doc and page entries)."""
    entries = {}
    if not path.exists():
        return entries
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        kind, file, value = line.split("\t")
        if kind == "lines":
            entries[(kind, file, "")] = int(value)
        else:
            entries[(kind, file, value)] = 0
    return entries


def apply(problems: list, entries: dict) -> list:
    """Problems the baseline does not cover, plus one problem per stale entry."""
    left, seen = [], set()
    for problem in problems:
        key, count = key_of(problem)
        if key is None or key not in entries:
            left.append(problem)
            continue
        seen.add(key)
        if key[0] == "lines" and count > entries[key]:
            left.append(f"{key[1]}: {count} lines, baseline allows {entries[key]} and limit is 150")
    for key in sorted(set(entries) - seen):
        left.append(f"stale baseline entry {'/'.join(k for k in key if k)}: "
                    f"remove it from scripts/source/baseline.txt")
    return left

