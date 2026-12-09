# DEC-0056: An opened hint lowers the rating by one step, shown on the rating buttons

- **Status:** accepted
- **Date:** 2026-12-09
- **Decided by:** the owner (Louis), in the chat: opening a hint "should affect the rating"; asked how, the owner
  chose "Lower by one step" and "Show it on the buttons".
- **Items affected:** STORY-0326 (hint field on cards and questions)
- **ADR:** none. The rule lives in the rehearsal and scheduling path; no crate boundary changes.

## Question

STORY-0326 gives cards and questions an optional hint that can be opened during rehearsal. Should opening it only be
recorded, or should it change the rating the scheduler receives, and if so, how, and does the learner see it?

## Options

1. **Only record it.** Scheduling ignores the hint. The interval then overstates how well the item is known.
2. **Cap at Hard.** Good and Easy become Hard. A hinted item never lapses.
3. **Lower by one step.** Easy becomes Good, Good becomes Hard, Hard becomes Again, Again stays Again.
4. **Cap at Good.** Only Easy is blocked. The mildest penalty.
5. **Count as Again.** Every hinted item is a lapse.

For visibility: show the effect on the rating buttons before the learner rates, or adjust the saved rating quietly.

## Decision

Option 3, shown on the buttons: once the hint is open, each rating the learner gives is saved one step lower
(Again stays Again), and the rating buttons say so before the learner rates.

## Rationale

The owner's choice. One step down keeps the learner's own judgement as the starting point while making the hint cost
something in every case. A hinted Hard becomes Again, which treats "recalled only with a hint and serious effort" as
not recalled. Showing it on the buttons means what the learner presses matches what is saved.

## Consequences

- STORY-0326's acceptance criteria change: the rating sent to FSRS-6 and SM-2 is the lowered one, and the run keeps
  both the rating pressed and the rating saved, so the review and the reports can tell them apart.
- After the hint is opened, each rating button shows the rating that will be saved (for example "Good, saved as
  Hard"); Again shows no change. The labels go through the translation catalogue.
- A rating that does not come from a button (for example an automatic rating from typed-answer comparison, if the
  run uses one) is lowered the same way.
- Opening the hint again in the same step lowers nothing further: one step per item per step.
