# `bootstrap_ci`

- **Kind:** function
- **Crate:** `repo_lint`
- **Source:** `src/bench_compare/bootstrap.rs:12`
- **Visibility:** `pub`

## Purpose

Bootstrap 95% interval of median(new) / median(base), each side resampled with replacement.
Seeded, so the same input always gives the same interval.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
