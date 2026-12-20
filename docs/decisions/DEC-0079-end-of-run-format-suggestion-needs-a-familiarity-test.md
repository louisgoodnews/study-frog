# DEC-0079: The end-of-run format suggestion: "outperforms" and "familiarity"

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** owner ("outperforms" means: within a run, the converted type has better reaction times than the
  original); the familiarity test, the margin and the per-run sample are the agent's choice, for the owner to confirm
- **Items affected:** STORY-0329, DEC-0073
- **ADR:** none

## Question

STORY-0329 criterion 7 says the end-of-run summary suggests a format "when a converted item outperforms its native form
and familiarity does not explain the difference".

## Decision

- **Outperforms** (owner): within one run, the converted format is faster than the item's original format. Reaction
  time is the time to a correct first answer (`format_outcome.latency_ms`).
- **Comparison** (agent): for each original format F and converted format C, within one run, compare the converted
  items (originally F, shown as C) with the items of the same run that stayed in F. Only correct first tries count.
  The suggestion needs at least `MIN_RUN_SAMPLE = 3` such tries in each group.
- **Margin** (agent): the median time of the converted group is at least 20% lower than the original group's median.
- **Familiarity** (agent): the item's familiarity just before its first try (from its review history, as the item
  page shows it). If the converted group's mean familiarity is more than 0.10 above the original group's, familiarity
  may explain the speed, so no suggestion is shown.
- The end-of-run summary shows one line for the format the run's converted items outperformed in, with both medians
  and the sample sizes. Nothing else changes.

## Consequences

- Criterion 7 is built as the rule above. The thresholds are constants in `studyfrog-report/src/format_suggest.rs`.
- The owner should confirm the margin, the sample and the familiarity gap; each is one constant.
