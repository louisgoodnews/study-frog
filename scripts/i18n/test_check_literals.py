import pathlib
import tempfile
import unittest

from check_literals import counts, load, lowered, problems, save
from ui_forms import count_literals


class CallTests(unittest.TestCase):
    def test_matches_ui_call_positions(self):
        text = 'ui.label("x"); ui.button("y"); RichText::new("z"); .on_hover_text("h");\n .hint_text("p")'
        self.assertEqual(count_literals(text), 5)

    def test_ignores_calls_with_no_literal(self):
        self.assertEqual(count_literals("ui.label(text); ui.button(label_for(x))"), 0)


class RatchetTests(unittest.TestCase):
    def test_new_literal_is_a_problem(self):
        found = problems({"a.rs": 3}, {"a.rs": 2})
        self.assertEqual(found, ["a.rs: 3 hard-coded UI literals, baseline allows 2"])

    def test_file_without_entry_has_no_allowance(self):
        self.assertEqual(len(problems({"new.rs": 1}, {})), 1)

    def test_lower_count_is_stale_until_written(self):
        found = problems({"a.rs": 1}, {"a.rs": 2})
        self.assertIn("stale baseline entry a.rs", found[0])

    def test_write_never_raises_an_entry(self):
        self.assertEqual(lowered({"a.rs": 5, "b.rs": 1}, {"a.rs": 2}), {"a.rs": 2})

    def test_write_drops_files_that_reached_zero(self):
        self.assertEqual(lowered({"a.rs": 0}, {"a.rs": 2}), {})

    def test_save_and_load_round_trip(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "b.txt"
            save({"crates/x/src/a.rs": 4}, path)
            self.assertEqual(load(path), {"crates/x/src/a.rs": 4})

    def test_counts_reads_crate_sources_only(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "crates/x/src").mkdir(parents=True)
            (root / "crates/x/src/a.rs").write_text('ui.label("a")\n', encoding="utf-8")
            (root / "other.rs").write_text('ui.label("b")\n', encoding="utf-8")
            self.assertEqual(counts(root), {"crates/x/src/a.rs": 1})


if __name__ == "__main__":
    unittest.main()
