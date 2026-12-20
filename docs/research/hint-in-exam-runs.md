# Hints in exam runs: comparison of options for STORY-0326

Date: 2026-12-20. Status: open, for the owner to decide. Item: STORY-0326 (criterion 5 reaches exam runs, see the
story's notes). This note compares options. It does not decide; the coordinator records the owner's decision.

## 1. The question

STORY-0326 lets a learner open an item's hint during rehearsal. An exam run (`RunMode::Exam`) is a different kind
of run: written answers only, scored against the reference, no ratings, and the run ends with a percentage and a
grade. Should an exam offer the hint of an item, and if it does, what should the hint do to the exam grade?

## 2. What the rules say today

- **Story (STORY-0326):** criteria 3 to 10 describe the hint in a rehearsal run: a collapsible that starts closed
  (3), no collapsible without a hint (4), a recorded hint event with the time since the prompt (5), the rating
  lowered one step (6 to 8), the run review (9), and familiarity (10). Notes at the end of the story say: "Open
  question before criterion 5 reaches exam runs: an exam takes only written answers (`exam.rs`), and no decision
  records whether a hint is offered there; this needs a RESEARCH entry first." No decision in `docs/decisions/`
  covers exams and hints. DEC-0056, DEC-0057 and DEC-0091 are all written for rehearsal ratings.
- **Exam rules (`docs/specs/exam-mode.md`, sections 2 to 7):**
  - Effect is always practice-only. An exam "assesses, it does not schedule". There are no ratings, and the
    spacing of reviews is not distorted by a test.
  - No skipping, no peeking ("the answer is never shown during the run"), no marks, no ratings, no going back.
  - Each answer is scored once against the reference (and rubric points) by the scoring engine. The verdict "does
    not change the score". The exam percentage is the mean of the item scores over all items; unanswered items
    count 0. Grades run from `A+` to `F` (section 5); pass is 60 %.
  - The run screen has "No show-answer, skip, marks or ratings; the hint line states the rules."
- **Grader (`crates/studyfrog-agent/src/exam_grade.rs`):** a model (or the keyword check) judges each rubric point
  and returns `met`. The grade share is `share_met`, so the score is a share of rubric points met, not a rating.
- **Exam engine (`crates/studyfrog-rehearsal/src/exam.rs`):** accepts only `Start`, `SubmitAnswer`, `Pause`,
  `Resume`, `Abort`, `Tick`. A hint action does not exist in an exam yet.

Consequence for the rules of DEC-0056 and DEC-0057: an exam has no rating to lower, so the one-step rule cannot
apply as written. Familiarity is folded from ratings, and an exam run saves none. So in every option the familiarity
rule (DEC-0057, criterion 10) does not reach an exam unless the owner adds a new rule for it.

## 3. Options

### Option A: no hint in exams

The exam screen shows no hint collapsible and the engine refuses a hint action (the same way it refuses `Flip`).
No hint event is recorded for an exam run. The exam percentage and grade are unchanged by the hint feature.

- **Effect on the exam grade:** none, because the hint cannot be opened.
- **Familiarity and reports:** exam runs add nothing; the hint-use reports see only rehearsal runs.
- **For:** matches the exam's purpose (a summative check of what the learner can write unaided). The exam already
  refuses every help action that exists (skip, peek, mark, rate, going back). A hint is help, so refusing it keeps
  the rule set consistent. It needs no new scoring rule, and the spec change is one sentence. It is the smallest
  change, and it does not add untested grade logic to a stage that is still in progress.
- **Against:** a learner who wants the nudge in a summative check gets none, even where they would use it in
  rehearsal. The hint text on an item then matters only in rehearsal, which the owner may see as a gap.

### Option B: a hint in exams that counts as a lowered grade

The hint is offered in the exam. Opening it lowers the item's score (a fixed share, a cap, or a lowered score),
and the result records how many items had a hint opened.

- **Effect on the exam grade:** the percentage falls when a hint is used. The size of the fall needs a new rule:
  DEC-0056's "one step" is defined on the four rating buttons, and an exam has none. Possible shapes are "the score
  of a hinted item is multiplied by a share", or "a hinted item's score is capped at a value". Neither is decided.
  Each shape changes the grade boundaries the learner sees (section 5 of the exam spec), so the owner would have to
  accept a number.
- **Familiarity and reports:** still nothing, unless the owner also wants exam results to feed familiarity. That
  would conflict with "an exam never changes your review schedule", so it is not recommended.
- **For:** the learner gets help where they need it, and the grade reports the help. This keeps the grade honest
  about how much was unaided, and it matches the spirit of DEC-0056 (the hint costs something, shown up front).
- **Against:** a new scoring rule needs its own decision, tests and a validation case in the exam grader. It
  changes what "an exam percentage" means, and the owner has not decided that. Pass and fail would then depend on
  the hint setting, which is a larger change to a summative grade than the story has asked for.

### Option C: a hint in exams that is only shown, not counted

The hint collapsible is shown in the exam and a hint event is recorded, but the score and grade do not change.
The result screen lists the items whose hint was opened.

- **Effect on the exam grade:** none.
- **Familiarity and reports:** the hint event exists, so the run review and the answer-time report can show it. The
  retention and familiarity reports still see nothing, since exam runs have no ratings.
- **For:** no new grade rule; the learner can still use the nudge; the record shows help use without changing the
  grade. It is the lowest-risk way to offer the feature in exams.
- **Against:** a grade that does not count the help makes the hint look free in a summative run. The result can
  show "hint opened" next to a grade, but the grade itself would overstate what the learner did unaided. It also
  adds a screen element to a strict mode that the spec currently describes as having no help at all.

## 4. Comparison

| | A: no hint | B: hint counts | C: hint shown only |
|---|---|---|---|
| Hint offered in the exam | no | yes | yes |
| Exam grade changes with a hint | no (not possible) | yes, by a rule still to decide | no |
| Hint event recorded | no | yes | yes |
| Familiarity affected | no | no (unless owner adds it) | no |
| Run review and answer-time report | no hint data for exams | shows hint data | shows hint data |
| Retention and familiarity reports | unchanged | unchanged | unchanged |
| New decision needed | a short spec line | a scoring rule and a number | a spec and screen rule |
| Consistent with exam rules | yes (no help) | partly (help, with a cost) | partly (help, no cost) |

## 5. Recommendation

Option A (no hint in exams) for now: it keeps the exam's rule of no help, needs no new grade rule, and leaves the
exam path untouched while the rehearsal part of STORY-0326 is built. Option B is the better fit if the owner wants
hints to be available in exams, but it needs its own decision on the score rule and its number first; option C
should not be chosen without that, because it would show help use next to an unchanged grade. In all three
options, exam runs should stay out of familiarity, as the exam spec already says they do not change the schedule.

This is a recommendation only. The owner decides.

## 6. Open question for the owner only

Should a learner be able to open an item's hint during an exam at all? If yes, should opening it lower that item's
score in the exam percentage (option B, with a share or a cap to be chosen), or should it be shown without
counting (option C)?

## 7. Sources and limits

- Read: `docs/planning/issues/stories/STORY-0326-hint-field-on-cards-and-questions.md`,
  `docs/decisions/DEC-0056-*.md`, `DEC-0057-*.md`, `DEC-0091-*.md`, `docs/specs/exam-mode.md`,
  `docs/specs/rehearsal-run.md` (exam section), `crates/studyfrog-agent/src/exam.rs`,
  `crates/studyfrog-agent/src/exam_grade.rs`, `crates/studyfrog-ui/src/exam_ui.rs` (outline only).
- Not read: the exam service and rehearsal tests, and the familiarity fold's handling of exam runs. The statement
  that exam runs save no ratings and feed no familiarity follows from the exam spec ("practice-only", "no ratings")
  and was not checked in code. The owner or the implementing task should confirm it before criterion 10 is built.
- No code was built, changed or run. No gate was run.
