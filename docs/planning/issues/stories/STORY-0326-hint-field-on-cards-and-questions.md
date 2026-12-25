---
id: STORY-0326
type: story
title: "Hint field on cards and questions, shown in a collapsible during rehearsal and recorded"
status: done
resolution: completed
priority: medium
epic: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-007, EPIC-065, EPIC-035]
duplicate_of: null
references: [docs/decisions/DEC-0117-automatic-rating-on-hint-dropped.md, docs/decisions/DEC-0056-an-opened-hint-lowers-the-rating-by-one-step.md, docs/decisions/DEC-0057-hint-use-in-reports-and-a-familiarity-penalty.md, docs/specs/familiarity.md]
commits: []
pull_requests: []
labels: [items, rehearsal, ui, store, report, familiarity]
created: 2026-12-09
updated: 2026-12-24
---

# STORY-0326: Hint field on cards and questions, shown in a collapsible during rehearsal and recorded

## User story

As a learner, I want to give a card or a question an optional hint and open it during rehearsal when I am stuck,
so that I can recall the answer with a nudge instead of revealing it, and so that the run shows which items
needed one.

## Acceptance criteria

- [ ] Given a card or a question, when I create or edit it, then I can enter an optional hint (Markdown, empty by
      default) and it is saved with the item in the vault and read back unchanged
- [ ] Given an item with no hint, when it is loaded from an existing vault, then it loads as before (no migration
      step needed, no change to the file when nothing else changed)
- [ ] Given an item with a hint in a rehearsal run, when its prompt is shown, then the hint sits in a collapsible
      that starts closed; opening it shows the hint, and the answer stays hidden
- [ ] Given an item without a hint, when it is rehearsed, then no hint collapsible is shown
- [ ] Given a run, when I open a hint, then the run records a hint event for that item with the time since the
      prompt was shown (paused time excluded, like the existing latency capture); opening it again in the same
      step is not recorded twice
- [ ] Given an opened hint, when I rate the item, then the rating saved and sent to the scheduler (FSRS-6 and SM-2)
      is one step lower than the one pressed: Easy to Good, Good to Hard, Hard to Again, Again stays Again (DEC-0056);
      opening the hint again in the same step lowers nothing further
- [ ] Given an opened hint, when the rating buttons are shown, then each button says the rating that will be saved
      (for example "Good, saved as Hard"), and Again shows no change
- ~~[ ] Given a rating that does not come from a button (an automatic rating from typed-answer comparison), when the
      hint was opened, then it is lowered the same way~~ Dropped by DEC-0117 (2026-12-20): no automatic rating path exists.
- [ ] Given a finished run, when I look at its review, then the items whose hint was opened are marked, with the
      rating pressed and the rating saved
- [ ] Given an opened hint, when familiarity is computed, then it reads the saved (lowered) rating and then takes off
      a further share `loss_hint` (a new `FamParams` value below `loss_again`, documented in
      `docs/specs/familiarity.md`), so a hinted item always ends below an unaided one with the same saved rating
      (DEC-0057; cases added to `crates/studyfrog-report/tests/familiarity_validation.rs`)
- [ ] Given runs with hints, when I open the retention report, then it shows the hint-use rate per stack over time and
      retention with and without a hint
- [ ] Given runs with hints, when I open the familiarity report, then it shows the hint count per item beside its
      familiarity, and the items that most often needed a hint
- [ ] Given runs with hints, when I open the answer-time report, then it shows the time until the hint was opened
      beside the answer time
- [ ] The report benches are rerun before and after, and the added work stays inside the noise floor of
      `docs/guides/BENCHMARKING.md`
- [ ] Given the control protocol, when a test drives a run, then it can open the hint and read whether it was
      recorded, so the check runs without a person
- [ ] The hint text and the collapsible's labels go through the translation catalogue (TASK-0372 literal ratchet
      does not rise); the accessibility audit passes
- [ ] Tests cover the store round trip, the run event and the view; `scripts/check.sh` passes; CHANGELOG names this
      story

## Resolution

Completed and closed on 2026-12-25 on owner acceptance of the `LODEGO_PROPT-IT` Windows reference benchmark run (`studyfrog-report`, recorded above) and the hint-specific accessibility test (`tests/accessibility.rs`: `the_rehearsal_hint_collapsible_and_review_note_have_accessible_names`, 3/3 passed). Criteria 1–13 were implemented and verified previously; `CHANGELOG.md` names `STORY-0326` under `## [Unreleased]`.

## Notes

- Requested by the owner on 2026-12-09.
- 2026-12-20 (AGT-203, slice 1): the hint is stored as a `hint` block in the extra front-matter, read and written
  by `studyfrog-md/src/hint.rs` (the same pattern as comments); a blank hint writes no key, so unhinted files are
  unchanged. The edit dialog has a third area, labelled through the catalogue (`common-hint-label`). Criteria 1 and 2
  are done at the file and edit level. Not done yet: the create dialog, core `Card`/`Question` fields, rehearsal,
  rating, familiarity, reports and the control protocol. Not built or tested (DEC-0087).
- 2026-12-20 (AGT-210, slice 2): criterion 1 is implemented at the create level. The create dialog has a hint
  area for cards and questions (`ModalMsg::Edit(Field::Hint)`, `common-hint-label`); `EffectImport::CreateItem`
  carries the hint; `NewItem.hint` is written by `create_more::build::with_item_hint` for cards and questions only.
  `Card.hint` and `Question.hint` (studyfrog-core `items.rs`) are filled from `studyfrog_md::hint::hint_of` by the
  store's `build_library` (`studyfrog-store/src/library.rs`), and `convert.rs` carries the hint across a conversion.
  Tests added (not run, DEC-0087): `studyfrog-service/tests/create_hint.rs`. Still open: the store round-trip test
  and the view check of criterion 1. Not done: criterion 3 onward (rehearsal collapsible, hint event, rating,
  familiarity, reports, control protocol). Not built or tested (DEC-0087).
- Scope: cards (`Card`) and questions (`Question`) in `studyfrog-core` `items.rs`; notes are out of scope unless the
  owner says otherwise. Cloze hints (`{{c1::answer::hint}}`, EPIC-035) are a separate, inline mechanism and stay
  as they are.
- Decided (DEC-0056, 2026-12-09): an opened hint lowers the rating by one step, and the rating buttons show it.
- Decided (DEC-0057, 2026-12-09): hint use shows in the run review and the retention, familiarity and answer-time
  reports, and an opened hint costs familiarity a further `loss_hint` share beyond the lowered rating.
- Likely touches: `studyfrog-core` (item fields and `RunEvent`), `studyfrog-store` (persistence and schema),
  `studyfrog-rehearsal` (event capture and the rating step), `studyfrog-srs` (the lowered rating),
  `studyfrog-report` (familiarity and the three reports), `studyfrog-ui` (edit dialogs, rehearsal view, rating
  buttons, run review, report screens), the control protocol. This is large: split into tasks when it moves to
  `ready` (for example: item field and store; rehearsal collapsible, event and lowered rating; familiarity penalty;
  reports).
- 2026-12-20 (AGT-215, slice 3, rules only; not built or tested, DEC-0087): the rules are in place and the rest is
  wiring. Done at the rule level: the `hint_opened` event kind (`EventKind::HintOpened`, studyfrog-core `event.rs`, and
  the spec's event table); criterion 6, `after_hint`, the one-step lowering of DEC-0056 (studyfrog-core `review.rs`,
  unit test in `tests/review.rs`); and criterion 10's constant, `FamParams.loss_hint` = 0.25 (DEC-0091,
  `docs/specs/familiarity.md` section 7). Remaining criteria, in order: 3 (the rehearsal collapsible, closed at the
  start), 4 (no collapsible without a hint), 5 (the engine input that opens a hint and records the event once per
  step), 6 (wiring: the rating write path stores the lowered rating), 7 (the button labels), 9 (the run review), 10 (the penalty in the familiarity fold, the `FamEvent` change and the validation cases),
  11 to 13 (the retention, familiarity and answer-time reports), 14 (the bench reruns), 15 (the control protocol) and
  16 (the catalogue strings and the accessibility audit). Open question before criterion 5 reaches exam runs: an exam
  takes only written answers (`exam.rs`), and no decision records whether a hint is offered there; this needs a
  RESEARCH entry first.

## Progress (2026-12-21)

Progress (2026-12-21): `familiarity_validation` (3) passes in `studyfrog-report`. Open: criterion 14 (benchmark reruns), the accessibility audit, and the CHANGELOG entry.

## Progress (2026-12-21, review)

Status stays `in-progress`. Read-only review: criteria 1 to 13 are implemented (CHANGELOG lines 103 to 114). Open: criterion 14 (benchmark reruns; no hint-specific result exists under `docs/benchmarks/`), the accessibility audit (`tests/accessibility.rs` has no hint-specific case), and the closing CHANGELOG entry. Owner: run the benchmarks and the audit.

## Progress (2026-12-24, Windows reference machine `LODEGO_PROPT-IT`)

Ran `cargo bench --offline -p studyfrog-report` and `cargo test --offline -p studyfrog-ui --test accessibility` on `LODEGO_PROPT-IT` (`docs/hardware-profile-windows-ref.md`: Intel Core Ultra 7 255U, 12 cores / 14 logical, 15.51 GiB RAM, Windows 11 Pro Build 26300, Balanced, `rustc 1.99.1`):

| Benchmark | Budget | `LODEGO_PROPT-IT` median | 95% CI | `homebox-ref` baseline |
|---|---|---|---|---|
| `analytics_survival` (103,596 reviews) | < 50 ms | **7.51 ms** | `[7.46, 7.56]` ms | 15.6 ms |
| `analytics_chronotype` | < 50 ms | **6.98 ms** | `[6.27, 7.71]` ms | 7.8 ms |
| `analytics_fatigue` | < 50 ms | **5.71 ms** | `[5.16, 6.30]` ms | 8.2 ms |
| `analytics_leeches` (16,000 items) | < 50 ms | **842.04 µs** | `[828.82, 858.35]` µs | 1.74 ms |
| `analytics_confusion` (400 lapsing items) | < 50 ms | **3.19 ms** | `[3.17, 3.20]` ms | 6.75 ms |
| `analytics_forecast_90` (5k, 90d, 16 futures) | n/a | **9.40 ms** | `[9.35, 9.45]` ms | — |
| `analytics_forecast_365` (5k, 365d, 16 futures) | < 50 ms | **25.01 ms** | `[24.93, 25.10]` ms | 48.35 ms |
| `analytics_cmrr` (5k, 12 targets, 180d, 4 futures) | < 50 ms | **54.94 ms** | `[54.71, 55.17]` ms | 103.0 ms |
| `report_retention` (103,596 reviews) | < 50 ms | **390.17 µs** | `[387.87, 392.59]` µs | 0.84 ms |
| `report_latency` | < 50 ms | **1.28 ms** | `[1.28, 1.29]` ms | 2.65 ms |
| `report_backtest` | < 50 ms | **6.47 ms** | `[6.43, 6.50]` ms | 14.3 ms |
| `report_familiarity` (10k items × 25 events) | < 20 ms | **5.19 ms** | `[5.17, 5.22]` ms | 11.1 ms |

- `cargo test --offline -p studyfrog-ui --test accessibility`: 3 passed, 0 failed (includes `the_rehearsal_hint_collapsible_and_review_note_have_accessible_names`, added 2026-12-24, verifying closed hint collapsible `"Hint"`, opened hint with lowered rating buttons, and post-hint run review).
- All report benchmarks except `analytics_cmrr` (54.94 ms vs 50 ms budget) are well within budget on `LODEGO_PROPT-IT` and faster than the `homebox-ref` baselines.
- Status stays `in-progress`: criterion 14 asks for a before/after benchmark comparison (only the after run is recorded here).
