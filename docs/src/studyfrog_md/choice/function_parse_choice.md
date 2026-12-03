# `parse_choice`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/choice.rs:58`
- **Visibility:** `pub`

## Purpose

Parse a card or question body into a choice block.

Lines before the first option form the prompt. Every option line must be `- [ ]` or `- [x]`
(`[X]` is accepted too), with leading indentation allowed. Blank lines are ignored.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
