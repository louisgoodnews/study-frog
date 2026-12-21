# DEC-0079: The end-of-run format suggestion: "outperforms" and "familiarity"

- **Status:** amended by DEC-0135 (2026-12-21): latency is dropped; the rule uses first-try accuracy and familiarity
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
- **Comparison** (agent, amended 2026-12-21): for each original format F and converted format C, within one run,
  compare the converted items (originally F, shown as C) with the items of the same run that stayed in F. Only correct
  first tries count. Latency is compared only between tries in the same response mode: typed (question) or flip
  (card). A card-to-question or question-to-card conversion therefore has no latency comparison, because its two groups
  answer in different modes. The suggestion needs at least `MIN_RUN_SAMPLE = 3` such tries in each group, within the
  same mode.
- **Margin** (agent): the median time of the converted group is at least 20% lower than the original group's median.
- **Familiarity** (agent): the item's familiarity just before its first try (from its review history, as the item
  page shows it). If the converted group's mean familiarity is more than 0.10 above the original group's, familiarity
  may explain the speed, so no suggestion is shown.
- The end-of-run summary shows one line for the format the run's converted items outperformed in, with both medians
  and the sample sizes. Nothing else changes.

## Consequences

- Criterion 7 is built as the rule above. The thresholds are constants in `studyfrog-report/src/format_suggest.rs`.
- Follow-up (code, not in this amendment): `format_suggest.rs` still compares latency across response modes and must
  be changed to group by mode. This needs a task.
- The owner should confirm the margin, the sample and the familiarity gap; each is one constant.
