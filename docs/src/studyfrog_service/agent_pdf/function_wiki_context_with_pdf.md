# `wiki_context_with_pdf`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/agent_pdf.rs:20`
- **Visibility:** `pub`

## Purpose

The context for the chosen stacks plus the text of pages `first` to `last` (0-based) of a PDF.
Pages without text are skipped; pages beyond the limits count as left out.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
