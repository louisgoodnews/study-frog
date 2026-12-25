"""Pure-Python ports of the repository policy checks (no bash required)."""

from __future__ import annotations

import re
import subprocess
from pathlib import Path

ALLOWED_DEPS: dict[str, frozenset[str]] = {
    "core": frozenset(),
    "config": frozenset({"core"}),
    "graph": frozenset(),
    "logging": frozenset(),
    "debugging": frozenset({"logging"}),
    "cli": frozenset({"logging", "debugging"}),
    "md": frozenset({"core"}),
    "store": frozenset({"core", "md", "config", "calendar", "board"}),
    "srs": frozenset({"core"}),
    "rehearsal": frozenset({"core", "srs"}),
    "slm": frozenset({"core"}),
    "agent": frozenset({"core"}),
    "pdf": frozenset({"md"}),
    "net": frozenset({"agent"}),
    "candle": frozenset({"slm"}),
    "speech": frozenset(),
    "report": frozenset({"core", "srs"}),
    "achieve": frozenset({"core"}),
    "board": frozenset({"core"}),
    "calendar": frozenset({"core"}),
    "ext": frozenset(),
    "i18n": frozenset(),
    "script": frozenset({"core"}),
    "service": frozenset(
        {
            "core", "md", "config", "calendar", "board", "store", "srs",
            "rehearsal", "slm", "achieve", "report", "ext", "agent", "pdf",
            "script", "logging", "debugging",
        }
    ),
    "ui": frozenset(
        {
            "core", "md", "config", "graph", "store", "srs", "rehearsal",
            "slm", "speech", "report", "achieve", "board", "calendar",
            "service", "ext", "agent", "pdf", "script", "logging",
            "debugging", "i18n",
        }
    ),
    "app": frozenset({"ui", "slm", "candle", "speech", "ext", "agent", "net", "logging"}),
}

_DEP_SECTION_RE = re.compile(r"^\[(?:dev-|build-)?dependencies\]\s*$")
_SECTION_RE = re.compile(r"^\[")
_SF_CRATE_DEP_RE = re.compile(r"^(studyfrog-[a-z0-9]+)")
_SF_EXAMPLE_DEP_RE = re.compile(r"^(studyfrog-[a-z0-9]+(?:-[a-z0-9]+)*)")


def extract_studyfrog_deps(toml_text: str, *, include_dev: bool = True, full_name: bool = False) -> list[str]:
    """Return dependency suffixes from Cargo.toml dependency sections."""
    deps: list[str] = []
    in_deps = False
    pattern = _SF_EXAMPLE_DEP_RE if full_name else _SF_CRATE_DEP_RE
    for raw in toml_text.splitlines():
        line = raw.strip()
        if _DEP_SECTION_RE.match(line):
            in_deps = include_dev or not line.startswith("[dev-")
            continue
        if _SECTION_RE.match(line):
            in_deps = False
            continue
        if not in_deps:
            continue
        match = pattern.match(line)
        if match:
            deps.append(match.group(1).removeprefix("studyfrog-"))
    return deps


def check_deps(root: Path) -> tuple[bool, list[str]]:
    """Enforce the crate dependency direction from ADR 0001."""
    errors: list[str] = []
    for crate, allowed in ALLOWED_DEPS.items():
        manifest = root / "crates" / f"studyfrog-{crate}" / "Cargo.toml"
        alt = root / "crates" / crate / "Cargo.toml"
        if alt.is_file():
            manifest = alt
        if not manifest.is_file():
            errors.append(f"missing {manifest.relative_to(root)}")
            continue
        for dep in extract_studyfrog_deps(manifest.read_text(encoding="utf-8"), include_dev=False):
            if dep not in allowed:
                errors.append(f"forbidden dependency: studyfrog-{crate} -> studyfrog-{dep}")
    examples_dir = root / "examples"
    if examples_dir.is_dir():
        for manifest in sorted(examples_dir.glob("*/Cargo.toml")):
            rel = manifest.relative_to(root)
            for dep in extract_studyfrog_deps(manifest.read_text(encoding="utf-8"), include_dev=True, full_name=True):
                if dep != "ext":
                    errors.append(
                        f"forbidden dependency: {rel} -> studyfrog-{dep} (examples use studyfrog-ext only)"
                    )
    return (not errors, errors if errors else ["check-deps: ok"])


def check_harness_glyphs(root: Path) -> tuple[bool, list[str]]:
    """Ensure egui_kittest harnesses in UI tests call allow_missing_glyphs() (DEC-0119)."""
    tests_dir = root / "crates" / "studyfrog-ui" / "tests"
    if not tests_dir.is_dir():
        return (True, ["check-harness-glyphs: ok (no UI tests dir)"])
    errors: list[str] = []
    for path in sorted(tests_dir.rglob("*.rs")):
        if path.name == "script_fonts.rs":
            continue
        text = path.read_text(encoding="utf-8")
        builders = text.count("Harness::builder()")
        if builders == 0:
            continue
        allowed = text.count("allow_missing_glyphs()")
        if builders > allowed:
            rel = path.relative_to(root)
            errors.append(
                f"harness without allow_missing_glyphs(): {rel} ({builders} builders, {allowed} allowed)"
            )
    return (not errors, errors if errors else ["check-harness-glyphs: ok"])


def check_impls(root: Path) -> tuple[bool, list[str]]:
    """Run tools/repo-lint impls check to enforce P1 (no inherent impl blocks)."""
    cmd = [
        "cargo", "run", "-q",
        "--manifest-path", str(root / "tools" / "repo-lint" / "Cargo.toml"),
        "--", "impls", str(root),
    ]
    proc = subprocess.run(cmd, cwd=root, capture_output=True, text=True)
    if proc.returncode == 0:
        return (True, ["check-impls: ok (no inherent impl blocks)"])
    out = [line for line in (proc.stdout + proc.stderr).splitlines() if line.strip()]
    out.append("Inherent impl blocks violate P1; use free functions.")
    return (False, out)
