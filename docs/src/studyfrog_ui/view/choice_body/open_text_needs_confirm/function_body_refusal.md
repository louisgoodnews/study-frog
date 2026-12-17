# `body_refusal`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/choice_body.rs:166`
- **Visibility:** `pub`

## Purpose

Why a choice question's body cannot be saved as it is, or `None` when it can. Open text is never refused here.
The body must parse as a choice (every option has text, a prompt comes first, one option is correct) and its
correct options must agree with the answer type. Refused text is never re-typed: the editor keeps it and says why.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
