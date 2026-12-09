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
    """Return `(errors, warnings)` for the `(tag, path)` pairs of the catalogue table and the `.ftl` files.

    A tag may come from several files; its keys are the union of them, and a key in two of its files is an error.
    """
    errors, warnings = [], []
    if "en" not in dict(langs):
        return ["no `en` entry in SOURCES (crates/studyfrog-i18n/src/embedded.rs)"], []
    english = keys_by_tag(langs, "en", errors)
    for tag in dict.fromkeys(tag for tag, _ in langs):
        found = keys_by_tag(langs, tag, errors)
        for key in sorted(set(found) - set(english)):
            errors.append(f"{tag}: key `{key}` is not in English")
        for key in sorted(set(english) - set(found)):
            text = f"{tag}: key `{key}` is missing"
            (errors if STRICT_MISSING else warnings).append(text)
    for path in ftl_files() if files is None else files:
        count = len(path.read_text(encoding="utf-8").splitlines())
        if count > MAX_FTL_LINES:
            errors.append(f"{rel(path)}: {count} lines, limit is {MAX_FTL_LINES}")
    return errors, warnings


def keys_by_tag(langs: list, tag: str, errors: list) -> dict:
    """The message ids of every file of `tag`, read as one set; a missing file or a repeated key is an error."""
    found: dict = {}
    for name, path in langs:
        if name != tag:
            continue
        if not path.exists():
            errors.append(f"{tag}: {rel(path)} does not exist")
            continue
        for key, value in message_keys(path).items():
            if key in found:
                errors.append(f"{tag}: key `{key}` is defined in more than one file")
            found[key] = value
    return found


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
    print(f"Catalogue checks passed ({len(dict.fromkeys(tag for tag, _ in langs))} languages, "
          f"{len(warnings)} warnings).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
