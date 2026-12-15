"""Tests for convert_choice_csv.py: run with `python3 -m unittest scripts/vault/test_convert_choice_csv.py`."""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(__file__))
import convert_choice_csv as c  # noqa: E402

HEADER = "stack,kind,title,front,back,tags\n"


class ConvertChoiceCsv(unittest.TestCase):
    def run_convert(self, body: str):
        with tempfile.TemporaryDirectory() as d:
            src, dst = os.path.join(d, "in.csv"), os.path.join(d, "out.csv")
            with open(src, "w", encoding="utf-8") as f:
                f.write(HEADER + body)
            written, skipped = c.convert(src, dst)
            with open(dst, encoding="utf-8") as f:
                return written, skipped, f.read()

    def test_single_answer_is_marked_and_typed_single(self):
        body = ('s,question,,"Q?\n\n- [ ] A) one\n- [ ] B) two","**Richtige Antworten:** B\n\n**Begründung:** because",t\n')
        written, skipped, text = self.run_convert(body)
        self.assertEqual((written, skipped), (1, []))
        self.assertIn("- [x] B) two", text)
        self.assertIn("- [ ] A) one", text)
        self.assertIn(",single", text)
        self.assertNotIn("Richtige Antworten", text)

    def test_several_answers_are_multiple(self):
        body = ('s,question,,"Q?\n\n- [ ] A) a\n- [ ] B) b\n- [ ] C) c","**Richtige Antworten:** A, C (Alle richtig)",t\n')
        _, _, text = self.run_convert(body)
        self.assertIn("- [x] A) a", text)
        self.assertIn("- [x] C) c", text)
        self.assertIn(",multiple", text)

    def test_zero_correct_is_skipped_not_guessed(self):
        body = ('s,question,,"Q?\n\n- [ ] A) a\n- [ ] B) b","**Richtige Antworten:** Keine (0 Antworten sind richtig)",t\n')
        written, skipped, _ = self.run_convert(body)
        self.assertEqual(written, 0)
        self.assertEqual(len(skipped), 1)

    def test_a_card_passes_through_unchanged(self):
        body = "s,card,,Front,Back,t\n"
        written, skipped, text = self.run_convert(body)
        self.assertEqual((written, skipped), (1, []))
        self.assertIn("s,card,,Front,Back,t,", text)


if __name__ == "__main__":
    unittest.main()
