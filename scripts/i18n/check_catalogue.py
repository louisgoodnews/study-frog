#!/usr/bin/env python3
"""Catalogue checks for the Fluent sources (TASK-0372, DEC-0052 section 7).

1. Key coverage. The languages are the `SOURCES` of studyfrog-i18n (see catalogue.py).
   - A key in a language file that English does not have is an ERROR: English is the source
     language, so an extra key is a broken catalogue.
   - An English key that a language lacks is a WARNING while the localization stories are open.
     It becomes an ERROR when the localization stories (EPIC-087) close: set STRICT_MISSING to True
     in that change.
2. Every `.ftl` file under crates/studyfrog-i18n/locales has at most MAX_FTL_LINES lines.

Parse errors and resolver errors are checked by the Rust tests in crates/studyfrog-i18n/tests.

Usage:
    python3 scripts/i18n/check_catalogue.py

Standard library only.
"""

from __future__ import annotations

import sys

from catalogue import ftl_files, message_keys, rel, sources

MAX_FTL_LINES = 300
STRICT_MISSING = False  # Becomes True when the localization stories close (EPIC-087).


def check(langs: list, files: list | None = None) -> tuple:
    """Return `(errors, warnings)` for the `(tag, path)` pairs of the catalogue table and the `.ftl` files."""
    errors, warnings = [], []
    tags = dict(langs)
    if "en" not in tags:
        return ["no `en` entry in SOURCES (crates/studyfrog-i18n/src/embedded.rs)"], []
    english = message_keys(tags["en"])
    for tag, path in langs:
        if not path.exists():
            errors.append(f"{tag}: {rel(path)} does not exist")
            continue
        found = message_keys(path)
        for key in sorted(set(found) - set(english)):
            errors.append(f"{tag}: key `{key}` is not in English")
        missing = sorted(set(english) - set(found))
        for key in missing:
            text = f"{tag}: key `{key}` is missing"
            (errors if STRICT_MISSING else warnings).append(text)
    for path in ftl_files() if files is None else files:
        count = len(path.read_text(encoding="utf-8").splitlines())
        if count > MAX_FTL_LINES:
            errors.append(f"{rel(path)}: {count} lines, limit is {MAX_FTL_LINES}")
    return errors, warnings


def main() -> int:
    langs = sources()
    errors, warnings = check(langs)
    for text in warnings:
        print(f"warning: {text}")
    if errors:
        print("Catalogue checks failed:", file=sys.stderr)
        for text in errors:
            print(f"  - {text}", file=sys.stderr)
        return 1
    print(f"Catalogue checks passed ({len(langs)} languages, {len(warnings)} warnings).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
