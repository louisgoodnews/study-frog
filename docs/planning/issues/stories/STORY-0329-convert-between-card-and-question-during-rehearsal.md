---
id: STORY-0329
type: story
title: "Convert a card into a question and a question into a card during a rehearsal, and report on format fit"
status: backlog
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
updated: 2026-12-16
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
