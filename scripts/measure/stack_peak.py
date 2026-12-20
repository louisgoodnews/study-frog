#!/usr/bin/env python3
"""Run a debug StudyFrog binary on a 1 MB main-thread stack and report the peak stack depth (TASK-0343).

The app has no stack probe. Temporary markers (never committed) print one line per point:
    STACK-MARK <point> 0x<address of a local at entry>
Depth = distance below the highest marked address. A run that overflows prints "has overflowed its stack".

Usage (click the screen while the binary runs for --seconds):
    python3 scripts/measure/stack_peak.py BINARY --screen "Stack view (French)" --seconds 20 \
        --machine "Windows 11, rustc 1.99.1" --append PATH

On Windows the stack is the binary's PE reserve; the script refuses unless it is 1 MB. Elsewhere it sets
RLIMIT_STACK to 1 MB for the child. Standard library only.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import struct
import subprocess
import sys
import tempfile

STACK_LIMIT = 1 << 20
PASS_LIMIT = 500_000
OVERFLOW_TEXT = "has overflowed its stack"
OVERFLOW_CODES = (0xC00000FD, -1073741571)
MARK = re.compile(r"STACK-MARK\s+(\S+)\s+0x([0-9a-fA-F]+)")
TABLE_HEADER = "| Screen | Point | Peak depth (bytes) | Exit | Overflow | Limit check |"


def pe_stack_reserve(path: pathlib.Path) -> int:
    """Return SizeOfStackReserve from a PE image (PE32 or PE32+)."""
    with open(path, "rb") as f:
        f.seek(0x3C)
        lfanew = struct.unpack("<I", f.read(4))[0]
        f.seek(lfanew)
        if f.read(4) != b"PE\0\0":
            raise ValueError(f"{path} is not a PE image")
        opt = lfanew + 24  # signature plus the 20-byte COFF header
        f.seek(opt)
        magic = struct.unpack("<H", f.read(2))[0]
        f.seek(opt + 72)
        if magic == 0x20B:
            return struct.unpack("<Q", f.read(8))[0]
        if magic == 0x10B:
            return struct.unpack("<I", f.read(4))[0]
        raise ValueError(f"unknown optional header magic {magic:#x}")


def peak_depths(text: str) -> dict[str, int]:
    """Depth in bytes of each marked point below the highest marked address."""
    marks = [(point, int(addr, 16)) for point, addr in MARK.findall(text)]
    if not marks:
        return {}
    base = max(addr for _, addr in marks)
    depths: dict[str, int] = {}
    for point, addr in marks:
        depths[point] = max(depths.get(point, 0), base - addr)
    return depths


def limit_child_stack() -> None:
    """Set the stack limit to 1 MB in the child (POSIX only)."""
    import resource

    resource.setrlimit(resource.RLIMIT_STACK, (STACK_LIMIT, STACK_LIMIT))


def run_binary(binary: str, seconds: float) -> tuple[str, int | None, bool]:
    """Run the binary for `seconds`. Return (output, exit code, timed out)."""
    kwargs: dict = {}
    if sys.platform != "win32":
        kwargs["preexec_fn"] = limit_child_stack
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen(
            [binary], stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, **kwargs
        )
        try:
            code = proc.wait(timeout=seconds)
            timed_out = False
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()
            code, timed_out = proc.returncode, True
        log.seek(0)
        return log.read().decode("utf-8", "replace"), code, timed_out


def rustc_version() -> str:
    try:
        return subprocess.run(["rustc", "--version"], capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return "unknown"


def report_rows(screen: str, text: str, code: int | None, timed_out: bool) -> list[str]:
    """Markdown rows for one run, one per marked point, largest depth first."""
    overflow = not timed_out and (OVERFLOW_TEXT in text or code in OVERFLOW_CODES)
    exit_text = "timeout (killed)" if timed_out else f"code {code}"
    depths = peak_depths(text)
    rows = [
        f"| {screen} | {point} | {depth} | {exit_text} | {'yes' if overflow else 'no'} | "
        f"{'FAIL' if depth > PASS_LIMIT else 'pass'} |"
        for point, depth in sorted(depths.items(), key=lambda kv: -kv[1])
    ]
    if not rows:
        rows.append(f"| {screen} | (no STACK-MARK lines) | - | {exit_text} | {'yes' if overflow else 'no'} | - |")
    return rows


def main() -> int:
    parser = argparse.ArgumentParser(description="Peak stack depth of a debug binary on 1 MB (TASK-0343).")
    parser.add_argument("binary", help="the debug studyfrog executable")
    parser.add_argument("--screen", required=True, help="screen name, as written in the table")
    parser.add_argument("--seconds", type=float, default=20.0, help="run time (default 20)")
    parser.add_argument("--machine", default="unrecorded", help="machine and toolchain, for the table")
    parser.add_argument("--append", type=pathlib.Path, help="append the rows to this Markdown file")
    args = parser.parse_args()

    binary = pathlib.Path(args.binary)
    if sys.platform == "win32":
        reserve = pe_stack_reserve(binary)
        if reserve != STACK_LIMIT:
            print(f"refused: {binary} reserves {reserve} bytes of stack, not 1 MB (move .cargo/config.toml aside)")
            return 2
        limit_note = f"PE reserve {reserve} bytes"
    else:
        limit_note = f"RLIMIT_STACK {STACK_LIMIT} bytes set for the child"

    text, code, timed_out = run_binary(str(binary), args.seconds)
    rows = report_rows(args.screen, text, code, timed_out)
    print(f"Machine: {args.machine}\nToolchain: {rustc_version()}\nBinary: {binary.name}; {limit_note}")
    print("\n".join([TABLE_HEADER, *rows]))

    if args.append:
        new_file = not args.append.exists() or args.append.stat().st_size == 0
        with open(args.append, "a", encoding="utf-8") as f:
            if new_file:
                f.write(TABLE_HEADER + "\n")
            f.write("\n".join(rows) + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
