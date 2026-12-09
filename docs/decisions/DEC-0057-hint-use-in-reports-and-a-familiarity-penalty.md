# DEC-0057: Hint use shows in the reports and costs familiarity beyond the lowered rating

- **Status:** accepted
- **Date:** 2026-12-09
- **Decided by:** the owner (Louis), in the chat: the reports "should show hint use" and it "should also impact
  familiarity negatively"; asked how, the owner chose an extra hint penalty and all four reports.
- **Items affected:** STORY-0326 (hint field on cards and questions); builds on DEC-0056
- **ADR:** none. The familiarity rule and the reports change; no crate boundary changes.

## Question

With DEC-0056 an opened hint saves the rating one step lower. Familiarity (`docs/specs/familiarity.md`,
`crates/studyfrog-report/src/familiarity.rs`) already follows the rating: Easy and Good add a gain, Hard and Again
take a share off (`loss_hard` 0.25, `loss_again` 0.50). Should a hint lower familiarity beyond the lowered rating, and
which reports should show hint use?

## Options

1. **Lowered rating only.** Familiarity reads the saved rating and nothing more. A hinted Good (saved as Hard) already
   turns a gain into a loss, but a hinted Easy (saved as Good) still gains as much as an unhinted Good.
2. **Extra hint penalty.** Besides the lowered rating, each opened hint takes off its own share of familiarity through
   a new parameter `loss_hint`, applied like `loss_hard`.

## Decision

Option 2, and hint use shows in the run review, the retention report, the familiarity report and the answer-time
report.

## Rationale

The owner's choice. A hint means the item was not recalled unaided, whatever rating results, so familiarity should
always fall short of an unaided answer with the same saved rating.

## Consequences

- `FamEvent::Rating` (or a new event) carries whether the hint was opened. After the rating step, an opened hint
  multiplies familiarity by `1 - loss_hint`. `loss_hint` joins `FamParams` with a default chosen and justified in the
  implementing task (it must stay below `loss_again`), and `docs/specs/familiarity.md` documents it.
- Familiarity reads the saved (lowered) rating, not the one pressed.
- Reports:
  - run review: per item, hint opened, rating pressed and rating saved (already in STORY-0326);
  - retention report: hint-use rate per stack over time, and retention with and without a hint;
  - familiarity report: hint count per item beside its familiarity, and the items that most often needed a hint;
  - answer-time report: time until the hint was opened, beside the answer time.
- The familiarity validation tests (`crates/studyfrog-report/tests/familiarity_validation.rs`) gain cases for a hinted
  rating; the report benches are rerun to show the added work stays inside the noise floor.
