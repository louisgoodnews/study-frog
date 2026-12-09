#!/usr/bin/env python3
"""Print the stack frame, copy count and demangled name of each function in a debug rlib.

Repeatable method for the frame table in docs/research/state-size-options.md (TASK-0342).
Frames are reservations from the prologue only: they are not stack depth (TASK-0343).

Usage:
    python3 scripts/measure/frame_sizes.py --rlib target/debug/deps/libstudyfrog_ui-*.rlib
    python3 scripts/measure/frame_sizes.py --text objdump.txt --filter 'studyfrog_ui::update::'
    python3 scripts/measure/frame_sizes.py --rlib RLIB --top 20 --objdump /usr/bin/llvm-objdump

Options:
    --rlib PATH      run `llvm-objdump -d -r -C PATH` (streamed, not stored)
    --text PATH      read objdump text from a file instead ('-' for stdin)
    --filter REGEX   keep only names that match (re.search on the stripped name)
    --top N          print at most N rows (default: all)
    --objdump PATH   objdump binary (default: llvm-objdump on PATH, then /usr/bin/llvm-objdump)

Rows are sorted largest frame first. Copy count is defined in frame_parse.py.
Standard library only.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import shutil
import subprocess
import sys

from frame_parse import measure

DEFAULT_OBJDUMP = "/usr/bin/llvm-objdump"


def objdump_lines(objdump: str, rlib: str):
    """Yield the lines of `objdump -d -r -C rlib` (relocations give the copy count), streamed."""
    proc = subprocess.Popen(
        [objdump, "-d", "-r", "-C", rlib], stdout=subprocess.PIPE, text=True, encoding="utf-8",
        errors="replace",
    )
    assert proc.stdout is not None
    yield from proc.stdout
    if proc.wait() != 0:
        raise SystemExit(f"objdump failed with status {proc.returncode}: {objdump} {rlib}")


def find_objdump(explicit: str | None) -> str:
    """Pick the objdump binary: the explicit path, then llvm-objdump on PATH, then the default."""
    if explicit:
        return explicit
    return shutil.which("llvm-objdump") or DEFAULT_OBJDUMP


def rows(table, pattern: str | None):
    """Return (frame, copies, name) rows, largest frame first, filtered by regex."""
    regex = re.compile(pattern) if pattern else None
    picked = [
        (frame, copies, name)
        for name, (frame, copies) in table.items()
        if regex is None or regex.search(name)
    ]
    return sorted(picked, key=lambda row: (-row[0], row[2]))


def format_rows(lines) -> str:
    """Format rows as a fixed-width table with a header."""
    out = [f"{'frame':>12}  {'copies':>6}  name"]
    out += [f"{frame:>12,}  {copies:>6}  {name}" for frame, copies, name in lines]
    return "\n".join(out)


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--rlib", type=pathlib.Path)
    source.add_argument("--text")
    parser.add_argument("--filter", dest="pattern")
    parser.add_argument("--top", type=int)
    parser.add_argument("--objdump")
    return parser.parse_args(argv)


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    if args.rlib is not None:
        lines = objdump_lines(find_objdump(args.objdump), str(args.rlib))
    elif args.text == "-":
        lines = sys.stdin
    else:
        lines = open(args.text, encoding="utf-8", errors="replace")
    table = measure(lines)
    picked = rows(table, args.pattern)
    if args.top is not None:
        picked = picked[: args.top]
    print(format_rows(picked))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
