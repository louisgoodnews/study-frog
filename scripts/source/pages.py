#!/usr/bin/env python3
"""Write the missing docs/src/ page of every documented top-level item.

The page follows docs/templates/item-doc.md. Its Purpose is the item's `///` comment, so an
item without one gets no page: write the comment first. Existing pages are never changed.

Usage:
    python3 scripts/source/pages.py            write missing pages
    python3 scripts/source/pages.py --dry-run  list them only

Standard library only.
"""

from __future__ import annotations

import pathlib
import re
import sys

import check_source as source

VISIBILITY = re.compile(r"^(pub(?:\([a-z]+\))?)\s")


def doc_lines(lines: list, index: int) -> list:
    """The `///` lines above the item at `index`, attributes skipped, without the markers."""
    i = index - 1
    while i >= 0 and lines[i].lstrip().startswith("#["):
        i -= 1
    found = []
    while i >= 0 and lines[i].lstrip().startswith("///"):
        found.append(lines[i].lstrip()[3:].removeprefix(" "))
        i -= 1
    return list(reversed(found))


def visibility(line: str) -> str:
    found = VISIBILITY.match(line)
    return f"`{found.group(1)}`" if found else "private"


def page(name: str, kind: str, crate: str, where: str, line: str, doc: list) -> str:
    purpose = "\n".join(doc).strip()
    return (f"# `{name}`\n\n"
            f"- **Kind:** {kind}\n"
            f"- **Crate:** `{crate}`\n"
            f"- **Source:** `{where}`\n"
            f"- **Visibility:** {visibility(line)}\n\n"
            f"## Purpose\n\n{purpose}\n\n"
            "## Notes\n\n"
            "Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,\n"
            "errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.\n")


def pages_of(path: pathlib.Path):
    """Yield (page path, text) for each documented item of one source file without a page."""
    crate = source.crate_dir(path)
    if crate is None or (crate / "src") not in path.parents:
        return
    rel = path.relative_to(crate / "src")
    if "tests" in rel.parts:
        return
    crate_name = source.crate_name(crate)
    lines = path.read_text(encoding="utf-8").splitlines()
    for index, line in enumerate(lines):
        found = source.ITEM.match(line)
        doc = doc_lines(lines, index) if found else []
        if not doc:
            continue
        kind = source.KIND_WORDS[found.group(1)]
        target = source.DOCS_SRC / crate_name / rel.with_suffix("") / f"{kind}_{found.group(2)}.md"
        if target.exists():
            continue
        where = f"src/{rel.as_posix()}:{index + 1}"
        yield target, page(found.group(2), kind, crate_name, where, line, doc)


def main(argv: list) -> int:
    dry_run = "--dry-run" in argv
    written = 0
    for path in source.rust_files():
        for target, text in pages_of(path):
            written += 1
            if dry_run:
                print(target.relative_to(source.ROOT).as_posix())
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8", newline="\n")
    print(f"{'Would write' if dry_run else 'Wrote'} {written} pages.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
