#!/usr/bin/env python3
"""Source checks for Rust code.

1. Every .rs file in the repository has at most MAX_LINES lines.
   Modules and crates have no line limit; they grow by adding files.
2. Every top-level item in a crate's src/ tree (outside any tests/ directory) has a `///` doc
   comment directly above it.
3. Every such item has a Markdown page at
       docs/src/<crate>/<path of the .rs file without extension>/<kind>_<name>.md
   for example docs/src/my_crate/parser/tokens/function_split.md.

Problems that existed when StudyFrog adopted these checks are listed in baseline.txt and
tolerated until fixed; see baseline.py (DEC-0022).

Usage:
    python3 scripts/source/check_source.py

Standard library only.
"""

from __future__ import annotations

import pathlib
import re
import sys

import baseline

ROOT = pathlib.Path(__file__).resolve().parents[2]
DOCS_SRC = ROOT / "docs" / "src"
MAX_LINES = 150
SKIPPED_DIRS = {"target", ".git", "worktrees"}

ITEM = re.compile(
    r"^(?:pub(?:\([a-z]+\))?\s+)?(?:(?:const|async|unsafe)\s+)*"
    r"(fn|struct|enum|trait|type|const|static)\s+([A-Za-z_]\w*)"
)
KIND_WORDS = {
    "fn": "function", "struct": "struct", "enum": "enum", "trait": "trait",
    "type": "type", "const": "const", "static": "static",
}


def nested_checkout(path: pathlib.Path) -> bool:
    """True inside another git checkout below the root, such as a cloned template."""
    return any((parent / ".git").exists() for parent in path.parents if ROOT in parent.parents)


def rust_files():
    for path in sorted(ROOT.rglob("*.rs")):
        if not SKIPPED_DIRS & set(path.relative_to(ROOT).parts) and not nested_checkout(path):
            yield path


def crate_dir(path: pathlib.Path):
    for parent in path.parents:
        if (parent / "Cargo.toml").exists():
            return parent
    return None


def crate_name(crate: pathlib.Path) -> str:
    text = (crate / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^name\s*=\s*"([^"]+)"', text, re.MULTILINE)
    return match.group(1).replace("-", "_") if match else crate.name


def has_doc(lines: list, index: int) -> bool:
    """True when the item at `index` is preceded by a `///` line, skipping attributes."""
    i = index - 1
    while i >= 0 and lines[i].lstrip().startswith("#["):
        i -= 1
    return i >= 0 and lines[i].lstrip().startswith("///")


def item_problems(path: pathlib.Path, crate: pathlib.Path, lines: list) -> list:
    rel = path.relative_to(crate / "src").with_suffix("")
    name_of_crate = crate_name(crate)
    problems = []
    for index, line in enumerate(lines):
        found = ITEM.match(line)
        if not found:
            continue
        kind, name = found.groups()
        where = f"{path.relative_to(ROOT).as_posix()}:{index + 1}"
        if not has_doc(lines, index):
            problems.append(f"{where}: {name} has no /// doc comment")
        doc = DOCS_SRC / name_of_crate / rel / f"{KIND_WORDS[kind]}_{name}.md"
        if not doc.exists():
            problems.append(f"{where}: missing {doc.relative_to(ROOT).as_posix()}")
    return problems


def check_file(path: pathlib.Path, problems: list) -> None:
    rel = path.relative_to(ROOT).as_posix()
    lines = path.read_text(encoding="utf-8").splitlines()
    if len(lines) > MAX_LINES:
        problems.append(f"{rel}: {len(lines)} lines, limit is {MAX_LINES}")

    crate = crate_dir(path)
    if crate is None:
        problems.append(f"{rel}: not inside a crate (no Cargo.toml above it)")
        return
    src = crate / "src"
    if src not in path.parents or "tests" in path.relative_to(src).parts:
        return
    problems.extend(item_problems(path, crate, lines))


def main() -> int:
    problems: list = []
    files = list(rust_files())
    for path in files:
        check_file(path, problems)
    problems = baseline.apply(problems, baseline.load())
    if problems:
        print("Source checks failed:", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1
    print(f"Source checks passed ({len(files)} .rs files).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
