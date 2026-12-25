import pathlib
import tempfile
import unittest

from check_catalogue import MAX_FTL_LINES, check


class CoverageTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = pathlib.Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def ftl(self, name, text):
        path = self.dir / name
        path.write_text(text, encoding="utf-8")
        return path

    def run_check(self, english, other=""):
        langs = [("en", self.ftl("en.ftl", english)), ("de", self.ftl("de.ftl", other))]
        return check(langs, files=[])

    def test_missing_key_is_an_error_when_strict_missing_is_enabled(self):
        errors, warnings = self.run_check("a = A\nb = B\n", "a = A\n")
        self.assertEqual(errors, ["de: key `b` is missing"])
        self.assertEqual(warnings, [])

    def test_language_key_missing_from_english_is_an_error(self):
        errors, _ = self.run_check("a = A\n", "a = A\nextra = X\n")
        self.assertEqual(errors, ["de: key `extra` is not in English"])

    def test_complete_catalogue_passes(self):
        self.assertEqual(self.run_check("a = A\n", "a = Hallo\n"), ([], []))

    def test_missing_english_entry_is_an_error(self):
        errors, _ = check([("de", self.ftl("de.ftl", "a = A\n"))], files=[])
        self.assertEqual(len(errors), 1)

    def test_ftl_over_the_cap_is_an_error(self):
        long = self.ftl("long.ftl", "a = A\n" * (MAX_FTL_LINES + 1))
        errors, _ = check([("en", self.ftl("en.ftl", "a = A\n"))], files=[long])
        self.assertIn(f"{MAX_FTL_LINES + 1} lines", errors[0])

    def test_ftl_at_the_cap_passes(self):
        exact = self.ftl("exact.ftl", "a = A\n" * MAX_FTL_LINES)
        errors, _ = check([("en", self.ftl("en.ftl", "a = A\n"))], files=[exact])
        self.assertEqual(errors, [])


if __name__ == "__main__":
    unittest.main()
