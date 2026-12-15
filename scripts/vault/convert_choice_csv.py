#!/usr/bin/env python3
"""Turn a CSV of multiple-choice questions into StudyFrog's choice format.

Some generators write the correct letters as text ("**Richtige Antworten:** A, B") and mark every option
`- [ ]`. This script marks the named options `- [x]`, adds the `answer_type` column (`single` for one correct
option, `multiple` for more) and drops the answer line from `back`. A row whose answer names no option is
reported and left out, not guessed.

    python3 scripts/vault/convert_choice_csv.py in.csv out.csv
"""
import csv
import re
import sys

OPTION = re.compile(r"^- \[ \] ([A-Z])\) ", re.MULTILINE)
ANSWER = re.compile(r"\*\*Richtige Antworten:\*\*([^\n]*)")
LETTER = re.compile(r"\b([A-Z])\b")


def correct_letters(back: str) -> list:
    """The letters named on the answer line, before any bracket: 'A, B, C (all)' gives A, B, C."""
    m = ANSWER.search(back)
    if not m:
        return []
    named = m.group(1).split("(")[0]
    return sorted(set(LETTER.findall(named)))


def convert_row(row: dict):
    """The converted row, or None when the row has no option to mark as correct."""
    options = OPTION.findall(row["front"])
    right = [l for l in correct_letters(row["back"]) if l in options]
    if not options or not right:
        return None
    front = OPTION.sub(lambda m: f"- [{'x' if m.group(1) in right else ' '}] {m.group(1)}) ", row["front"])
    back = ANSWER.sub("", row["back"]).strip()
    kind = "single" if len(right) == 1 else "multiple"
    return [row["stack"], row["kind"], row["title"], front, back, row["tags"], kind]


def convert(src: str, dst: str) -> tuple:
    """Write the converted file; return (written, skipped) counts and the skipped stacks and titles."""
    written, skipped = 0, []
    with open(src, newline="", encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    with open(dst, "w", newline="", encoding="utf-8") as f:
        out = csv.writer(f)
        out.writerow(["stack", "kind", "title", "front", "back", "tags", "answer_type"])
        for row in rows:
            if row["kind"] != "question" or not OPTION.search(row["front"]):
                out.writerow([row["stack"], row["kind"], row["title"], row["front"], row["back"], row["tags"], ""])
                written += 1
                continue
            converted = convert_row(row)
            if converted is None:
                skipped.append(f"{row['stack']}: {row['front'].splitlines()[0][:60]}")
                continue
            out.writerow(converted)
            written += 1
    return written, skipped


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    written, skipped = convert(sys.argv[1], sys.argv[2])
    print(f"wrote {written} rows to {sys.argv[2]}; skipped {len(skipped)}")
    for line in skipped:
        print("  skipped:", line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
