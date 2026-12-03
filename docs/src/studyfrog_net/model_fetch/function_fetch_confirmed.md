# `fetch_confirmed`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/model_fetch.rs:13`
- **Visibility:** `pub`

## Purpose

Fetches every file of `plan` into `dir`. `confirm` is asked first, with the whole plan (its title, source and sizes);
when it answers no, nothing is contacted and nothing is written. `on_progress` receives the file name and progress.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
