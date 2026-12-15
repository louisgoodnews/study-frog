---
id: TASK-0384
type: task
title: "Convert text-marked choice question CSVs to the import format"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [scripts/vault/convert_choice_csv.py, scripts/vault/test_convert_choice_csv.py]
commits: [2b17fe0d]
pull_requests: []
labels: [tooling, import]
created: 2026-12-15
updated: 2026-12-15
---

# TASK-0384: Convert text-marked choice question CSVs to the import format

## Description

Gemini-written question files mark the correct options in the answer line (`**Richtige Antworten:** B, D`), not
with `- [x]` in the front and not with an `answer_type` column. The importer grades choice questions only from
`- [x]` marks, so these files imported with no correct answers.

`scripts/vault/convert_choice_csv.py` rewrites each row so the importer grades it:

- correct options are marked `- [x]`, the others stay `- [ ]`;
- `answer_type` is `single` for one correct option and `multiple` for more;
- the answer line is dropped from the back.

A row that names no option is skipped and reported. The two Gemini files converted 9 rows and skipped 1.

## Definition of done

- The converter writes a CSV the importer reads with the same graded answers as the source text.
- `scripts/vault/test_convert_choice_csv.py` covers single, multiple, and skipped rows (4 tests pass).
- Gate passes.
