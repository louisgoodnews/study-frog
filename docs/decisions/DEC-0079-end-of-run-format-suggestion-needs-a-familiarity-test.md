# DEC-0079: The end-of-run format suggestion needs a definition of "outperforms" and of "familiarity"

- **Status:** proposed (agent decision, awaiting owner review)
- **Date:** 2026-12-18
- **Decided by:** agent on STORY-0329 (criterion 7), for owner review
- **Items affected:** STORY-0329, DEC-0073
- **ADR:** none

## Question

STORY-0329 criterion 7 says the end-of-run summary suggests a format "when a converted item outperforms its native form
and familiarity does not explain the difference". The format-fit data (DEC-0073) gives first-try accuracy by format per
item. Two terms are not defined: what "outperforms" means, and how familiarity is separated from the format.

## Options

1. **Accuracy gap with a minimum sample.** The converted format's first-try accuracy exceeds the native format's by a
   margin, with at least `MIN_ARM_SAMPLE` scored first tries in each format. The margin is not chosen here.
2. **Control for familiarity.** Familiarity is the item's familiarity score (`studyfrog-report::familiarity`). The
   suggestion is shown only when the two items' familiarity at the time of each first try is close, or when the gap
   stays after a familiarity adjustment. The closeness and the adjustment are not chosen here.
3. **Compare the item with other items of the same deck.** Does not use the item's own history; not proposed.

## Decision

Not decided. The criterion needs the owner to fix the margin, the sample rule and the familiarity test. No end-of-run
suggestion is shown yet. Criterion 7 stays open on STORY-0329.

## Consequences

- Criterion 7 stays open. The run summary screen does not change in this slice.
