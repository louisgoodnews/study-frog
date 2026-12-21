---
id: TASK-0388
type: task
title: "format suggestion compares latency only within one response mode"
status: done
resolution: completed
priority: medium
story: STORY-0329
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0329]
duplicate_of: null
references: [docs/decisions/DEC-0079-end-of-run-format-suggestion-needs-a-familiarity-test.md, crates/studyfrog-report/src/format_suggest.rs]
commits: [5c1a2c14]
pull_requests: []
labels: [report, study-format]
estimate: 2
created: 2026-12-21
updated: 2026-12-21
---

# TASK-0388: format suggestion compares latency only within one response mode

## Description

DEC-0079 was amended on 2026-12-21: latency is compared only between tries in the same response mode (typed for
questions, flip for cards). A card-to-question or question-to-card conversion has no latency comparison, because its two
groups answer in different modes.

`studyfrog-report/src/format_suggest.rs` still compares latency across response modes. Change it to group by mode, with
the sample rule (`MIN_RUN_SAMPLE = 3`) applied within each mode.

## Definition of done

- [ ] Latency comparison groups tries by response mode, as DEC-0079 states.
- [ ] A card-to-question or question-to-card conversion produces no latency comparison.
- [ ] Tests cover the same-mode comparison and the mixed-mode case.
- [ ] `scripts/check.sh` passes.
- [ ] CHANGELOG line under Unreleased names this item.

## Resolved (2026-12-21)

Owner chose to drop latency and use first-try accuracy and familiarity (DEC-0135). Done in 5c1a2c14.

## Blocked (2026-12-21, superseded)

Blocked on an owner decision. `FitFormat` has only two variants, `Card` (flip) and `Question` (typed). Every
conversion between them crosses response modes, so under the amended DEC-0079 no latency comparison can ever qualify
and the suggestion could never appear. Owner must choose: (a) drop latency from the rule and decide on accuracy and
familiarity only; (b) normalise time within each mode and compare the normalised values; or (c) keep the suggestion
disabled until a third same-mode format exists. Nothing is implemented.
