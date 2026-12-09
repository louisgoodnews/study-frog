import pathlib
import tempfile
import unittest

from check_plurals import hits_in, load


def scan(text):
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / "a.rs"
        path.write_text(text, encoding="utf-8")
        return hits_in(path)


class PluralTests(unittest.TestCase):
    def test_count_chooses_between_two_strings(self):
        self.assertEqual(len(scan('let s = if n == 1 { "" } else { "s" };\n')), 1)

    def test_suffix_split_over_lines_is_a_hit(self):
        text = "format!(\"{n} item{}\",\n    if count == 1 {\n        \"\"\n    } else {\n        \"s\"\n    })\n"
        self.assertTrue(scan(text))

    def test_error_branch_with_one_string_is_not_a_hit(self):
        self.assertEqual(scan('if items.len() == 0 { return Err("empty"); }\n'), [])

    def test_comparison_without_if_is_not_a_hit(self):
        self.assertEqual(scan('let label = count == 1; let other = "a";\n'), [])

    def test_decimal_is_not_a_zero_or_one(self):
        self.assertEqual(scan('if total == 0.5 { "a" } else { "b" }\n'), [])


class AllowListTests(unittest.TestCase):
    def test_missing_file_allows_nothing(self):
        self.assertEqual(load(pathlib.Path("/nonexistent/plural-allow.txt")), set())

    def test_rows_are_path_and_line_and_comments_are_skipped(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "allow.txt"
            path.write_text("# note\ncrates/a/src/x.rs\tif n == 1 {\n", encoding="utf-8")
            self.assertEqual(load(path), {("crates/a/src/x.rs", "if n == 1 {")})


if __name__ == "__main__":
    unittest.main()
