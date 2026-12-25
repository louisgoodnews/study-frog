#!/usr/bin/env python3
"""Cross-platform local CI runner for StudyFrog (Windows, Linux, macOS).

Examples:
  python3 scripts/ci/local_ci.py --list
  python3 scripts/ci/local_ci.py --fast
  python3 scripts/ci/local_ci.py --os host --jobs 1
  python3 scripts/ci/local_ci.py --os all --fast
  python3 scripts/ci/local_ci.py --os linux --wsl-distro Ubuntu --fast
  python3 scripts/ci/local_ci.py --smoke --binary target/release/studyfrog
"""

from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from checks import CheckResult, CheckSpec, DEFAULT_TRIPLES, build_checks


def host_os() -> str:
    """Return normalized host OS name: linux, windows, or macos."""
    system = platform.system().lower()
    if system.startswith("win"):
        return "windows"
    if system == "darwin":
        return "macos"
    return "linux"


def repo_root() -> Path:
    """Return repository root directory."""
    return Path(__file__).resolve().parents[2]


def installed_targets() -> set[str]:
    """Return installed rustup target triples, or empty set if rustup is unavailable."""
    if shutil.which("rustup") is None:
        return set()
    proc = subprocess.run(["rustup", "target", "list", "--installed"], capture_output=True, text=True)
    if proc.returncode != 0:
        return set()
    return {line.strip() for line in proc.stdout.splitlines() if line.strip()}


def run_smoke(binary: Path) -> list[CheckResult]:
    """Run release artifact smoke checks matching .github/workflows/release.yml."""
    if not binary.is_file():
        return [CheckResult("smoke", "FAIL", 0.0, f"binary not found: {binary}")]
    results: list[CheckResult] = []
    for label, args in (("smoke-print-paths", ["--print-paths"]), ("smoke-logs", ["logs", "--tail", "5"])):
        t0 = time.monotonic()
        proc = subprocess.run([str(binary), *args], capture_output=True, text=True)
        dt = time.monotonic() - t0
        detail = "" if proc.returncode == 0 else (proc.stdout + proc.stderr).strip()
        results.append(CheckResult(label, "PASS" if proc.returncode == 0 else "FAIL", dt, detail))
    return results


def _wsl_path(win_path: Path | str) -> str:
    raw = str(win_path).replace("\\", "/")
    if len(raw) >= 2 and raw[1] == ":" and raw[0].isalpha():
        drive = raw[0].lower()
        rest = raw[2:].lstrip("/")
        return f"/mnt/{drive}/{rest}"
    return raw


def _run_wsl(target_os: str, root: Path, args: argparse.Namespace) -> list[CheckResult]:
    t0 = time.monotonic()
    flags = ["--os", "host", "--jobs", str(args.jobs)]
    if args.fast:
        flags.append("--fast")
    if args.only:
        flags.extend(["--only", args.only])
    if args.skip:
        flags.extend(["--skip", args.skip])
    inner = (
        f"cd '{_wsl_path(root)}' && "
        f"CARGO_TARGET_DIR='{args.wsl_target_dir}' "
        f"python3 scripts/ci/local_ci.py {' '.join(flags)}"
    )
    cmd = ["wsl", "-d", args.wsl_distro, "--", "bash", "-lc", inner]
    if args.dry_run:
        return [CheckResult(f"wsl:{target_os}", "SKIP", 0.0, "dry-run: " + " ".join(cmd))]
    proc = subprocess.run(cmd)
    dt = time.monotonic() - t0
    return [CheckResult(f"wsl:{target_os}", "PASS" if proc.returncode == 0 else "FAIL", dt)]


def _select_checks(specs: list[CheckSpec], args: argparse.Namespace) -> list[CheckSpec]:
    only = {s.strip() for s in args.only.split(",") if s.strip()} if args.only else None
    skip = {s.strip() for s in args.skip.split(",") if s.strip()} if args.skip else set()
    selected: list[CheckSpec] = []
    for spec in specs:
        if args.fast and not spec.fast:
            continue
        if only is not None and spec.name not in only:
            continue
        if spec.name in skip:
            continue
        selected.append(spec)
    return selected


def run_for_os(target_os: str, root: Path, args: argparse.Namespace) -> list[CheckResult]:
    """Run checks for one target OS on this host, via WSL, or via cross-target cargo check."""
    current = host_os()
    if target_os == current:
        selected = _select_checks(build_checks(), args)
        results: list[CheckResult] = []
        for spec in selected:
            if args.dry_run:
                results.append(CheckResult(spec.name, "SKIP", 0.0, f"dry-run: {spec.description}"))
                continue
            print(f"\n==> [{current}] {spec.name}: {spec.description}", flush=True)
            t0 = time.monotonic()
            status, detail = spec.run(root, args.jobs, None)
            dt = time.monotonic() - t0
            print(f"    {status} ({dt:.2f}s)", flush=True)
            if detail and status == "FAIL":
                print(detail, flush=True)
            results.append(CheckResult(spec.name, status, dt, detail))
        return results

    if current == "windows" and target_os == "linux" and shutil.which("wsl"):
        print(f"\n==> [wsl:{args.wsl_distro}] running Linux CI", flush=True)
        return _run_wsl(target_os, root, args)

    triple = args.target or DEFAULT_TRIPLES[target_os]
    if triple in installed_targets():
        t0 = time.monotonic()
        cmd = ["cargo", "check", "--workspace", "--target", triple]
        if args.dry_run:
            return [CheckResult(f"cross:{triple}", "SKIP", 0.0, "dry-run: " + " ".join(cmd))]
        proc = subprocess.run(cmd, cwd=root, capture_output=True, text=True)
        dt = time.monotonic() - t0
        detail = "" if proc.returncode == 0 else (proc.stdout + proc.stderr).strip()[-1500:]
        return [CheckResult(f"cross:{triple}", "PASS" if proc.returncode == 0 else "FAIL", dt, detail)]

    reason = f"requires {target_os} runner or rustup target {triple} (not installed)"
    return [CheckResult(f"target:{target_os}", "SKIP", 0.0, reason)]


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """Parse command-line arguments."""
    parser = argparse.ArgumentParser(description="Run StudyFrog CI checks locally on any OS.")
    parser.add_argument("--os", dest="target_os", default="host", choices=("host", "linux", "windows", "macos", "all"))
    parser.add_argument("--target", help="Optional Rust target triple for cross-checking foreign OSes.")
    parser.add_argument("--fast", action="store_true", help="Run fast static/policy/Python gates only.")
    parser.add_argument("--only", help="Comma-separated check names to run.")
    parser.add_argument("--skip", help="Comma-separated check names to skip.")
    parser.add_argument("--jobs", type=int, default=0, help="Pass -j N to cargo commands.")
    parser.add_argument("--smoke", action="store_true", help="Run release binary smoke checks.")
    parser.add_argument("--binary", help="Path to studyfrog binary for --smoke.")
    parser.add_argument("--wsl-distro", default="Ubuntu", help="WSL distro used when targeting linux from Windows.")
    parser.add_argument(
        "--wsl-target-dir",
        default="/home/louisgoodnews/.cache/studyfrog-wsl-target",
        help="CARGO_TARGET_DIR inside WSL.",
    )
    parser.add_argument("--json", dest="json_out", help="Write JSON report to this path.")
    parser.add_argument("--list", action="store_true", help="List available checks and exit.")
    parser.add_argument("--dry-run", action="store_true", help="Print planned checks without running them.")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    """Entry point for the local cross-platform CI runner."""
    args = parse_args(argv)
    if args.list:
        for spec in build_checks():
            tier = "fast" if spec.fast else "full"
            print(f"{spec.name:<20} [{tier}] {spec.description}")
        return 0

    os.environ.setdefault("RUST_MIN_STACK", "16777216")
    os.environ.setdefault("CARGO_PROFILE_DEV_DEBUG", "0")
    os.environ.setdefault("CARGO_PROFILE_TEST_DEBUG", "0")

    root = repo_root()
    targets = ["linux", "windows", "macos"] if args.target_os == "all" else [host_os() if args.target_os == "host" else args.target_os]
    all_results: dict[str, list[CheckResult]] = {}

    if args.smoke:
        default_bin = root / "target" / "release" / ("studyfrog.exe" if host_os() == "windows" else "studyfrog")
        all_results[f"smoke:{host_os()}"] = run_smoke(Path(args.binary) if args.binary else default_bin)
    else:
        for target in targets:
            all_results[target] = run_for_os(target, root, args)

    failed = 0
    print("\n=== Local CI Summary ===")
    for label, results in all_results.items():
        print(f"[{label}]")
        for r in results:
            note = f" — {r.detail.splitlines()[0]}" if r.detail and r.status == "SKIP" else ""
            print(f"  {r.status:<4} {r.name:<20} {r.duration_s:6.2f}s{note}")
            if r.status == "FAIL":
                failed += 1

    if args.json_out:
        payload = {k: [r.__dict__ for r in v] for k, v in all_results.items()}
        Path(args.json_out).write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")

    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
