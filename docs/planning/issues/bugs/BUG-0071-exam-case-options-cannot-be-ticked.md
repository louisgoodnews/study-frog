---
id: BUG-0071
type: bug
title: "In an exam, a case's options are plain text, so an exam can only be answered by typing"
status: fixed
resolution: fixed
priority: medium
severity: major
story: STORY-0241
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0241]
duplicate_of: null
references: [agent/fix-exam-choice-options, 455d33fc]
commits: [334606e6]
pull_requests: []
labels: [ui, exam, control]
created: 2026-12-15
updated: 2026-12-15
---

# BUG-0071: In an exam, a case's options are plain text, so an exam can only be answered by typing

## Observed behaviour

In a mock exam a case study shows its options as plain text, so they cannot be picked. The exam
can only be answered by typing. The control protocol has no way to choose an option
(`rehearse choose` does not cover an exam case).

## Expected behaviour

The exam card draws a case's options as checkboxes. Submitting locks the ticked choice
("Choice: ...") with the optional justification. The choice is graded by the same rule as answer
mode (`score_case`, shared by both paths), recorded as the item's score, and the grade is
requested after the finish is recorded. `rehearse choose <n[,n]>` ticks exactly those options.
A case in an exam refuses `rehearse answer` and asks for the choice first. Open items keep the
typed answer. Notes stay out of exams. See STORY-0241.

## Steps to reproduce

1. Start a mock exam that contains a case study with options.
2. Look at the case: the options are text, not checkboxes.
3. Try `rehearse choose 1` through the control protocol: it is refused or has no effect.

## Environment

- Commit or version: main at 31be882b
- OS / toolchain: any

## Root cause

The exam card never drew the options as choices, and the choice grading and the control commands
for it were never merged to main. The work exists on `agent/fix-exam-choice-options` (455d33fc),
written against an older layout: `run_update.rs`, `control_words.rs` and `control_cmd.rs` have
since been split (`run_update/engine.rs`, `control_words_items.rs`, `control_plan/rehearse.rs`),
so the branch cannot be merged as it is. It has to be re-applied on the new layout.

## Resolution

Filled in when fixed: the commits on `fix/bug-0071-exam-choice`, the regression tests, and the
gate run.
