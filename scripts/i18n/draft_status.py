#!/usr/bin/env python3
"""Count the keys that still carry the draft-review marker, per language (EPIC-087).

A translation file is a draft until a native speaker reviews it. Its header comment says so:

    # Draft translation (de), not yet reviewed by a native speaker. Source: locales/en/home.ftl.

Every key of a marked file counts as a draft key. The review removes the marker from a file once the
file is checked. This script prints, for each language directory, how many keys are still drafts, so
the native review can be tracked. It changes nothing.

Usage:
    python3 scripts/i18n/draft_status.py

Standard library only.
"""

from __future__ import annotations

import re
import sys

from catalogue import I18N, message_keys

MARKER = re.compile(r"^# Draft translation \(([^)]+)\), not yet reviewed by a native speaker\.")
SOURCE_TAG = "en"


def language_status(folder) -> tuple:
    """`(total keys, draft keys, marked files, files)` for one locale directory."""
    total = draft = marked = 0
    paths = sorted(folder.glob("*.ftl"))
    for path in paths:
        keys = len(message_keys(path))
        total += keys
        if is_marked(path, folder.name):
            draft += keys
            marked += 1
    return total, draft, marked, len(paths)


def is_marked(path, tag: str) -> bool:
    """True when the file's header carries the draft marker for its own language."""
    for line in path.read_text(encoding="utf-8").splitlines():
        found = MARKER.match(line)
        if found and found.group(1) == tag:
            return True
    return False


def main() -> int:
    folders = sorted(p for p in (I18N / "locales").iterdir() if p.is_dir() and p.name != SOURCE_TAG)
    print(f"{'language':<10} {'draft keys':>10} {'all keys':>9} {'marked files':>13}")
    total_draft = 0
    for folder in folders:
        total, draft, marked, files = language_status(folder)
        total_draft += draft
        print(f"{folder.name:<10} {draft:>10} {total:>9} {marked:>6}/{files:<6}")
    print(f"{len(folders)} languages, {total_draft} draft keys still awaiting native review.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
