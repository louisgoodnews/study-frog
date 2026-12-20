#!/usr/bin/env python3
"""Binary size and start-up peak memory, with and without the Noto script fonts (TASK-0386).

Builds nothing: pass two binaries that were built elsewhere, one per feature set. The script
reports their sizes and the delta. With --run-seconds it also starts each binary and samples its
peak resident memory (see peak_rss.py for what each platform can measure).

Usage:
    python3 scripts/measure/size_mem.py --without-fonts BIN_NO --with-fonts BIN_YES
    python3 scripts/measure/size_mem.py --without-fonts BIN_NO --with-fonts BIN_YES \
        --run-seconds 10 --without-args "--profile x" --with-args "--profile x"

Options:
    --without-fonts PATH   binary built without the script fonts (required)
    --with-fonts PATH      binary built with all script fonts (required)
    --run-seconds N        start each binary and sample it for N seconds (default: no run)
    --without-args STR     extra arguments for the run of the first binary (shell-quoted)
    --with-args STR        extra arguments for the run of the second binary (shell-quoted)

Standard library only. The machine description is printed with the figures.
"""

from __future__ import annotations

import argparse
import os
import shlex
import sys

from machine_info import describe
from peak_rss import run_sampled

KIB = 1024
MIB = 1024 * 1024


def check_file(path: str) -> str:
    """Return the path if it is a regular file, else stop with a message."""
    if not os.path.isfile(path):
        raise SystemExit(f"not a file: {path}")
    return path


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--without-fonts", required=True, type=check_file)
    parser.add_argument("--with-fonts", required=True, type=check_file)
    parser.add_argument("--run-seconds", type=float)
    parser.add_argument("--without-args", default="")
    parser.add_argument("--with-args", default="")
    return parser.parse_args(argv)


def size_lines(without: str, with_fonts: str) -> list[str]:
    """Size of each binary in bytes and MB, and the difference, one line each."""
    size_a, size_b = os.path.getsize(without), os.path.getsize(with_fonts)
    return [
        f"without script fonts: {size_a:>14,} bytes  ({size_a / MIB:.2f} MiB)  {without}",
        f"with script fonts:    {size_b:>14,} bytes  ({size_b / MIB:.2f} MiB)  {with_fonts}",
        f"delta:                {size_b - size_a:>+14,} bytes  ({(size_b - size_a) / MIB:+.2f} MiB)",
    ]


def memory_lines(label: str, path: str, extra: str, seconds: float) -> list[str]:
    """Run one binary for `seconds`, and return its peak and current RSS in kB and MiB."""
    result = run_sampled([path, *shlex.split(extra)], seconds)
    peak, current = result["peak_kb"], result["current_kb"]
    if peak is None:
        return [f"{label}: no memory figure on {sys.platform} (see peak_rss.py)"]
    return [
        f"{label}: peak {peak:,} kB ({peak / KIB:.1f} MiB), last sample {current} kB, exit {result['exit']}",
    ]


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    print("\n".join(describe()))
    print()
    print("\n".join(size_lines(args.without_fonts, args.with_fonts)))
    if args.run_seconds:
        print()
        print("\n".join(memory_lines("without script fonts", args.without_fonts,
                                     args.without_args, args.run_seconds)))
        print("\n".join(memory_lines("with script fonts", args.with_fonts,
                                     args.with_args, args.run_seconds)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
