"""Check definitions for the cross-platform local CI runner."""

from __future__ import annotations

import json
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

from policies import check_deps, check_harness_glyphs, check_impls

DEFAULT_TRIPLES: dict[str, str] = {
    "linux": "x86_64-unknown-linux-gnu",
    "windows": "x86_64-pc-windows-msvc",
    "macos": "aarch64-apple-darwin",
}


@dataclass(frozen=True)
class CheckResult:
    """Outcome of a single local CI check."""

    name: str
    status: str  # PASS, FAIL, SKIP
    duration_s: float
    detail: str = ""


@dataclass(frozen=True)
class CheckSpec:
    """Single check entry in the local CI gate."""

    name: str
    fast: bool
    description: str
    run: Callable[[Path, int, str | None], tuple[str, str]]


def _run_cmd(cmd: list[str], cwd: Path) -> tuple[bool, str]:
    proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if proc.returncode == 0:
        return (True, "")
    tail = (proc.stdout + "\n" + proc.stderr).strip().splitlines()[-12:]
    return (False, "\n".join(tail))


def _cmd_check(cmd_builder: Callable[[Path, int], list[str]]) -> Callable[[Path, int, str | None], tuple[str, str]]:
    def _runner(root: Path, jobs: int, _triple: str | None) -> tuple[str, str]:
        ok, detail = _run_cmd(cmd_builder(root, jobs), root)
        return ("PASS" if ok else "FAIL", detail)

    return _runner


def _policy_check(fn: Callable[[Path], tuple[bool, list[str]]]) -> Callable[[Path, int, str | None], tuple[str, str]]:
    def _runner(root: Path, _jobs: int, _triple: str | None) -> tuple[str, str]:
        ok, lines = fn(root)
        return ("PASS" if ok else "FAIL", "\n".join(lines) if not ok else "")

    return _runner


def _fmt_workspace(root: Path, _jobs: int, _triple: str | None) -> tuple[str, str]:
    """Run cargo fmt per package to avoid Windows os error 206 command-line overflow."""
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=root,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        return ("FAIL", proc.stderr.strip())
    pkgs = [p["name"] for p in json.loads(proc.stdout)["packages"]]
    for pkg in pkgs:
        ok, detail = _run_cmd(["cargo", "fmt", "-p", pkg, "--check"], root)
        if not ok:
            return ("FAIL", f"{pkg}:\n{detail}")
    return ("PASS", f"{len(pkgs)} packages")


def _jobs_flag(jobs: int) -> list[str]:
    return ["-j", str(jobs)] if jobs > 0 else []


def _py_cmd(*args: str) -> list[str]:
    return [sys.executable, *args]


def _tool_manifest(root: Path) -> str:
    return str(root / "tools" / "repo-lint" / "Cargo.toml")


def build_checks() -> list[CheckSpec]:
    """Return the full ordered list of CI gate checks matching scripts/check.sh."""
    py = _py_cmd
    return [
        CheckSpec("fmt-workspace", True, "cargo fmt -p <pkg> --check", _fmt_workspace),
        CheckSpec(
            "repo-lint-fmt",
            True,
            "repo-lint cargo fmt --check",
            _cmd_check(lambda r, _j: ["cargo", "fmt", "--manifest-path", _tool_manifest(r), "--check"]),
        ),
        CheckSpec(
            "repo-lint-clippy",
            False,
            "repo-lint clippy -D warnings",
            _cmd_check(
                lambda r, j: ["cargo", "clippy", "-q", "--manifest-path", _tool_manifest(r), *_jobs_flag(j), "--", "-D", "warnings"]
            ),
        ),
        CheckSpec(
            "repo-lint-test",
            False,
            "repo-lint cargo test",
            _cmd_check(lambda r, j: ["cargo", "test", "-q", "--manifest-path", _tool_manifest(r), *_jobs_flag(j)]),
        ),
        CheckSpec(
            "clippy",
            False,
            "cargo clippy --workspace --all-targets -D warnings",
            _cmd_check(lambda r, j: ["cargo", "clippy", "--workspace", "--all-targets", *_jobs_flag(j), "--", "-D", "warnings"]),
        ),
        CheckSpec(
            "test",
            False,
            "cargo test --workspace",
            _cmd_check(lambda r, j: ["cargo", "test", "--workspace", *_jobs_flag(j)]),
        ),
        CheckSpec("deps", True, "ADR 0001 dependency direction", _policy_check(check_deps)),
        CheckSpec("harness-glyphs", True, "UI harness allow_missing_glyphs policy", _policy_check(check_harness_glyphs)),
        CheckSpec("impls", False, "no inherent impl blocks (repo-lint)", _policy_check(check_impls)),
        CheckSpec("planning-check", True, "planning.py check", _cmd_check(lambda _r, _j: py("scripts/planning/planning.py", "check"))),
        CheckSpec(
            "planning-tests",
            True,
            "scripts/planning unit tests",
            _cmd_check(lambda _r, _j: py("-m", "unittest", "discover", "-s", "scripts/planning", "-p", "test_*.py")),
        ),
        CheckSpec("source-check", True, "check_source.py", _cmd_check(lambda _r, _j: py("scripts/source/check_source.py"))),
        CheckSpec(
            "source-tests",
            True,
            "scripts/source unit tests",
            _cmd_check(lambda _r, _j: py("-m", "unittest", "discover", "-s", "scripts/source", "-p", "test_*.py")),
        ),
        CheckSpec("i18n-catalogue", True, "check_catalogue.py", _cmd_check(lambda _r, _j: py("scripts/i18n/check_catalogue.py"))),
        CheckSpec("i18n-plurals", True, "check_plurals.py", _cmd_check(lambda _r, _j: py("scripts/i18n/check_plurals.py"))),
        CheckSpec("i18n-literals", True, "check_literals.py", _cmd_check(lambda _r, _j: py("scripts/i18n/check_literals.py"))),
        CheckSpec(
            "i18n-tests",
            True,
            "scripts/i18n unit tests",
            _cmd_check(lambda _r, _j: py("-m", "unittest", "discover", "-s", "scripts/i18n", "-p", "test_*.py")),
        ),
        CheckSpec(
            "measure-tests",
            True,
            "scripts/measure unit tests",
            _cmd_check(lambda _r, _j: py("-m", "unittest", "discover", "-s", "scripts/measure", "-p", "test_*.py")),
        ),
        CheckSpec("agents-lint", True, "forum.py lint", _cmd_check(lambda _r, _j: py("scripts/agents/forum.py", "lint"))),
        CheckSpec(
            "agents-tests",
            True,
            "scripts/agents unit tests",
            _cmd_check(lambda _r, _j: py("-m", "unittest", "discover", "-s", "scripts/agents", "-p", "test_*.py")),
        ),
        CheckSpec(
            "ci-tests",
            True,
            "scripts/ci unit tests",
            _cmd_check(lambda _r, _j: py("-m", "unittest", "discover", "-s", "scripts/ci", "-p", "test_*.py")),
        ),
    ]
