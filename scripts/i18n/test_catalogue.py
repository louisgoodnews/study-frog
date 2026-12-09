import pathlib
import tempfile
import unittest

from catalogue import message_keys, sources

TABLE = '''pub const SOURCES: &[(&str, &str)] = &[
    ("en", include_str!("../locales/en/common.ftl")),
    ("de", include_str!("../locales/de/common.ftl")),
];
'''


class SourcesTests(unittest.TestCase):
    def test_reads_tags_and_resolves_paths_from_the_table(self):
        with tempfile.TemporaryDirectory() as tmp:
            src = pathlib.Path(tmp) / "src"
            src.mkdir()
            table = src / "embedded.rs"
            table.write_text(TABLE, encoding="utf-8")
            found = sources(table)
        self.assertEqual([tag for tag, _ in found], ["en", "de"])
        self.assertEqual(found[1][1].parts[-3:], ("locales", "de", "common.ftl"))


class MessageKeyTests(unittest.TestCase):
    def test_messages_only(self):
        text = "# comment\n-term = x\nkey-one = A\n    .attr = B\nkey-two = { $n }\n  more\n"
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "a.ftl"
            path.write_text(text, encoding="utf-8")
            keys = message_keys(path)
        self.assertEqual(keys, {"key-one": "A", "key-two": "{ $n }"})


if __name__ == "__main__":
    unittest.main()
