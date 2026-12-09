---
id: STORY-0326
type: story
title: "Hint field on cards and questions, shown in a collapsible during rehearsal and recorded"
status: backlog
resolution: null
priority: medium
epic: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-007, EPIC-065, EPIC-035]
duplicate_of: null
references: [docs/decisions/DEC-0056-an-opened-hint-lowers-the-rating-by-one-step.md]
commits: []
pull_requests: []
labels: [items, rehearsal, ui, store]
created: 2026-12-09
updated: 2026-12-09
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
- [ ] Given a rating that does not come from a button (an automatic rating from typed-answer comparison), when the
      hint was opened, then it is lowered the same way
- [ ] Given a finished run, when I look at its review, then the items whose hint was opened are marked, with the
      rating pressed and the rating saved
- [ ] Given the control protocol, when a test drives a run, then it can open the hint and read whether it was
      recorded, so the check runs without a person
- [ ] The hint text and the collapsible's labels go through the translation catalogue (TASK-0372 literal ratchet
      does not rise); the accessibility audit passes
- [ ] Tests cover the store round trip, the run event and the view; `scripts/check.sh` passes; CHANGELOG names this
      story

## Resolution

When closed: what was delivered. When dropped: why the story is no longer wanted.

## Notes

- Requested by the owner on 2026-12-09.
- Scope: cards (`Card`) and questions (`Question`) in `studyfrog-core` `items.rs`; notes are out of scope unless the
  owner says otherwise. Cloze hints (`{{c1::answer::hint}}`, EPIC-035) are a separate, inline mechanism and stay
  as they are.
- Decided (DEC-0056, 2026-12-09): an opened hint lowers the rating by one step, and the rating buttons show it.
- Open for the owner before work starts:
  - Should the reports (retention, answer time) show hint use? Not in this story unless decided.
- Likely touches: `studyfrog-core` (item fields and `RunEvent`), `studyfrog-store` (persistence and schema),
  `studyfrog-rehearsal` (event capture), `studyfrog-ui` (edit dialogs, rehearsal view, run review), the control
  protocol. Split into tasks when it moves to `ready`.
