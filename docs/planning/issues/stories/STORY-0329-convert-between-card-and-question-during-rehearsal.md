---
id: STORY-0329
type: story
title: "Convert a card into a question and a question into a card during a rehearsal, and report on format fit"
status: in-progress
resolution: null
priority: medium
epic: EPIC-082
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0260]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [report, formats]
estimate: null
created: 2026-12-16
updated: 2026-12-18
---

# STORY-0329: Convert a card into a question and a question into a card during a rehearsal, and report on format fit

## User story

As a learner, I want to turn a card into a question, or a question into a card, while I am rehearsing, without
leaving the run, so that I can try the format that suits the content and see how each format works for my items.

## Acceptance criteria

- [ ] During a rehearsal run, a card can be converted into a question and a question into a card, and the run continues with the converted item.
- [ ] Each conversion is logged with the item, the original and new format, and the run.
- [ ] The report shows format fit per item: how often each format was used, and first-try accuracy by format, with the sample size stated.
- [ ] The conversion is reversible and does not lose the item's review history.
- [ ] The report is available without the conversion feature being used; no benefit is shown below a stated minimum sample.
- [ ] The creation menu suggests a better-fit format when the content is too long for the chosen one.
- [ ] The end-of-run summary suggests a format when a converted item outperforms its native form and familiarity does not explain the difference.

## Notes

### Context

Raised by the owner on 2026-12-16 as a new story. Follows STORY-0260 (randomised format comparison), which logs
first-try accuracy by format within the same deck.

### Future direction

The application should later suggest the best-fit item type for a piece of content (for example, a card or a
question), based on the format-fit data gathered by this story. The suggestion is not part of this story and needs
its own item once the data exists.

### Decisions (owner, 2026-12-16)

- A converted card keeps its answer text as the question's reference answer. The conversion does not ask for a new one.
- The best-fit suggestion first appears in the creation menu when the content is too long for the chosen format.
- It also appears at the end of a run, when a converted item performs better than its native form and familiarity does not explain the difference.

### Progress (slice 1, data and report)

- Done in this slice: `studyfrog_core::convert` converts a card into a question and back, keeping the answer text as
  the reference answer and the item's identity; `studyfrog_store` migration V41 adds the conversion log
  (`format_conversion`) and an item format on outcomes (`format_outcome.item_format`); the service logs each conversion
  with its item, both formats and the run (`format_compare::convert`); `studyfrog_report::format_fit` gives first-try
  accuracy per format with its sample size, and no comparison below `MIN_ARM_SAMPLE`.
- Decision: the format-fit report keys on the item's card or question format, stored with the outcome. It does not
  reuse the STORY-0260 presentation format (flip, type, cloze, match), which is what an item is shown in, not what
  it is. The outcome logging is the same `insert_outcome_row` path. See DEC-0073.

### Progress (slice 2, rehearsal conversion)

- Done: the run screen has a "Make a question" / "Make a card" button in the reveal row of a card or question, before
  the answer is shown (not in an exam, a case study or a choice item). The engine action `Action::Convert(FitFormat)`
  presents the item as the other format (a question is typed, a card is flipped) and keeps its position, prompt and
  answer. Each conversion is logged with the item, both formats and the run (`format_conversion`). The `rehearse
  convert card|question` control command does the same. Decision DEC-0076.
- Done: the outcome log stores the format the item was presented in (`format_outcome.item_format`, from
  `presented_fit`), so the format-fit report has its per-format data for compared items.
- Checked: `rehearse-convert` screen in `scripts/ui-capture/shots.py` at 960x540 (scale 1.25) shows the button on a
  card and the typed presentation after the conversion; the scratch vault's index holds the logged row.

### Progress (slice 3, format-fit screen and round trip)

- Done: the item page's Learning tab has a "Format fit" section (criteria 3 and 5). It reads
  `studyfrog_service::format_fit_item::item_fit_lines` through the item's extras load, so it shows without any conversion.
  Captured at 960x540 (scale 1.25) with the `item-fit` shot: the heading and the hint render; the rows are below the fold
  and were not read in the picture.
- Done: `studyfrog_core::convert` keeps a question's `accepted`, `rubric` and `min_score` beside the card
  (`QuestionFields`), so the round trip is lossless (criterion 4). Tests: `studyfrog-core/tests/convert.rs`. DEC-0077.
- Open, owner decision: the creation-menu threshold for "too long" (criterion 6, DEC-0078).
- Open, owner decision: the end-of-run rule for "outperforms" and "familiarity" (criterion 7, DEC-0079).
- Open, owner check: the 1600x900 check (DEC-0065).

### Review (2026-12-20)

Criteria 1 to 7 are built. The owner decided DEC-0078 (too long = more than 100 tokens) and DEC-0079 (familiarity
and "outperforms" definitions); both are accepted. Criterion 6 is the creation-menu note under a long answer
(`tests/long_answer_hint.rs`). Criterion 7 is the end-of-run line: the store query (`format_suggest_run`), the service
grouping with each try's familiarity (`format_suggest_run`), the rule (`format_suggest`) and the summary line. The
story stays in progress for the 1600x900 check (DEC-0065), which is the owner's.

### Remaining work

- Criterion 7: built (DEC-0079). Not yet checked in the running app. The service test with review history is written
  (`tests/format_run_suggest.rs`: a level-familiarity suggestion and a familiarity-explained `None`), not yet built.
- Persisting the conversion to the item file is not in the criteria text; DEC-0076 keeps it out for now (DEC-0077).
- Outcomes are logged only for items that the STORY-0260 comparison assigns; the format-fit rows are empty for the rest.
- The 1600x900 check (DEC-0065) is the owner's.
