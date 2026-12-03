# `credited_fraction`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/choice_scheme.rs:21`
- **Visibility:** `pub`

## Purpose

The credited fraction (0 to 1) of `picked` against `correct` under `scheme`.

All-or-nothing gives 1 only when the chosen options are exactly the correct ones. Zapechelnyuk
gives 1/k when at least one chosen option is correct, k being the number chosen, and 0 otherwise
(nothing chosen is 0). Count-based partial credit is (correct chosen minus wrong chosen) divided
by the correct total, never below 0.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
