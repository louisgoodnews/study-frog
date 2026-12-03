import unittest

from baseline import apply, key_of

LONG = "crates/a/src/x.rs: 212 lines, limit is 150"
NODOC = "crates/a/src/x.rs:9: parse has no /// doc comment"
NOPAGE = "crates/a/src/x.rs:9: missing docs/src/a/x/function_parse.md"


class KeyTests(unittest.TestCase):
    def test_size_problem(self):
        self.assertEqual(key_of(LONG), (("lines", "crates/a/src/x.rs", ""), 212))

    def test_doc_and_page_problems_ignore_the_line(self):
        self.assertEqual(key_of(NODOC)[0], ("doc", "crates/a/src/x.rs", "parse"))
        self.assertEqual(key_of(NOPAGE)[0], ("page", "crates/a/src/x.rs", "parse"))

    def test_other_problems_have_no_key(self):
        self.assertIsNone(key_of("x.rs: not inside a crate (no Cargo.toml above it)")[0])


class ApplyTests(unittest.TestCase):
    def test_listed_problems_pass(self):
        entries = {("lines", "crates/a/src/x.rs", ""): 212, ("doc", "crates/a/src/x.rs", "parse"): 0}
        self.assertEqual(apply([LONG, NODOC], entries), [])

    def test_unlisted_problem_fails(self):
        self.assertEqual(apply([NOPAGE], {}), [NOPAGE])

    def test_file_may_not_grow(self):
        entries = {("lines", "crates/a/src/x.rs", ""): 200}
        self.assertEqual(len(apply([LONG], entries)), 1)

    def test_fixed_problem_makes_its_entry_stale(self):
        result = apply([], {("doc", "crates/a/src/x.rs", "parse"): 0})
        self.assertIn("stale baseline entry doc/crates/a/src/x.rs/parse", result[0])


if __name__ == "__main__":
    unittest.main()
