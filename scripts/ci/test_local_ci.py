"""Unit tests for scripts/ci."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import checks
import local_ci
import policies


class PoliciesTest(unittest.TestCase):
    def test_extract_studyfrog_deps_reads_all_dep_sections(self) -> None:
        sample = """
[package]
name = "studyfrog-demo"

[dependencies]
studyfrog-core = { path = "../core" }
serde = "1"

[dev-dependencies]
studyfrog-md = { path = "../md" }

[features]
studyfrog-ignored = []

[build-dependencies]
studyfrog-config = { path = "../config" }
"""
        self.assertEqual(policies.extract_studyfrog_deps(sample), ["core", "md", "config"])

    def test_check_deps_flags_forbidden_dep(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for crate in policies.ALLOWED_DEPS:
                manifest = root / "crates" / f"studyfrog-{crate}" / "Cargo.toml"
                manifest.parent.mkdir(parents=True, exist_ok=True)
                content = '[dependencies]\nstudyfrog-ui = { path = "../ui" }\n' if crate == "core" else "[dependencies]\n"
                manifest.write_text(content, encoding="utf-8")
            ok, errors = policies.check_deps(root)
            self.assertFalse(ok)
            self.assertIn("forbidden dependency: studyfrog-core -> studyfrog-ui", errors)

    def test_check_harness_glyphs_flags_missing_allow(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            tests = root / "crates" / "studyfrog-ui" / "tests"
            tests.mkdir(parents=True)
            (tests / "bad.rs").write_text("let h = Harness::builder().build();\n", encoding="utf-8")
            (tests / "good.rs").write_text("let h = Harness::builder().allow_missing_glyphs().build();\n", encoding="utf-8")
            (tests / "script_fonts.rs").write_text("let h = Harness::builder().build();\n", encoding="utf-8")
            ok, errors = policies.check_harness_glyphs(root)
            self.assertFalse(ok)
            self.assertEqual(len(errors), 1)
            self.assertIn("bad.rs", errors[0])


class LocalCiTest(unittest.TestCase):
    def test_build_checks_has_unique_names(self) -> None:
        names = [spec.name for spec in checks.build_checks()]
        self.assertEqual(len(names), len(set(names)))
        self.assertIn("fmt-workspace", names)
        self.assertIn("deps", names)
        self.assertIn("ci-tests", names)

    def test_select_checks_respects_fast_only_skip(self) -> None:
        specs = checks.build_checks()
        args = local_ci.parse_args(["--fast", "--only", "deps,clippy,i18n-catalogue", "--skip", "i18n-catalogue"])
        selected = [s.name for s in local_ci._select_checks(specs, args)]
        self.assertEqual(selected, ["deps"])

    def test_wsl_path_conversion(self) -> None:
        self.assertEqual(local_ci._wsl_path(Path("C:/Users/demo/repo")), "/mnt/c/Users/demo/repo")


if __name__ == "__main__":
    unittest.main()
