# `guarded`

- **Kind:** function
- **Crate:** `studyfrog_pdf`
- **Source:** `src/limits.rs:43`
- **Visibility:** `pub`

## Purpose

Run `work` on its own thread. A panic becomes [`PdfError::Crashed`] and running over the time limit
becomes [`PdfError::Timeout`] (the thread is left to finish by itself; it holds nothing the caller needs).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
