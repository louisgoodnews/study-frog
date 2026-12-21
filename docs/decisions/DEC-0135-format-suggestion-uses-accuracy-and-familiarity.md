# DEC-0135: The format suggestion uses first-try accuracy and familiarity, not latency

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner ("drop latency and use accuracy and familiarity")
- **Research:** TASK-0388 (the same-response-mode latency fix was blocked because the Card and Question formats always
  cross modes, so no latency comparison could ever qualify)
- **Items affected:** DEC-0079 (its outperforms, comparison, margin and summary wording), TASK-0388, STORY-0329
- **ADR:** none

## Question

DEC-0079 compares the median time to a correct first try. Between the two formats (card and question) every
conversion crosses response modes, so the latency rule can never produce a suggestion. What should the rule measure?

## Decision

1. Latency is dropped from the format suggestion.
2. "Outperforms" means first-try accuracy: the share of first tries that were right, counting right and wrong tries
   alike, in the converted group and the original group of the same run.
3. The converted group's accuracy must exceed the original group's by at least `GAIN = 0.10` (ten percentage points).
   The owner confirmed this value on 2026-12-21.
4. The familiarity rule (DEC-0079) is unchanged: the converted group's mean familiarity may be at most 0.10 above the
   original group's, so familiarity does not explain the accuracy.
5. The sample rule is unchanged: at least `MIN_RUN_SAMPLE = 3` first tries in each group, right or wrong.
6. The summary line shows both accuracies as percentages and the sample sizes.

## Consequences

- `studyfrog-report/src/format_suggest.rs` and its tests, `studyfrog-service/src/format_suggest_run.rs` and its
  integration test, and the summary line in the UI now follow this rule. Twelve locale strings were rewritten; the
  non-English wording was drafted without a native-speaker review and needs one; the owner accepted that review as an open item.
- Latency is still recorded (`format_outcome.latency_ms`); it is just not used by the suggestion.
- TASK-0388 is done once the gate passes.
