# `V11`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_later/v10_to_v14.rs:11`
- **Visibility:** `pub(crate)`

## Purpose

How typed answers compared with the reference (history, no foreign keys). `engine` names the
runtime that compared them, because scores of different runtimes are not interchangeable.
Shuffling is a switch of its own: it can go with any order. Runs stored with the old order
`shuffled` become sequential runs with the switch on.
Calendar entries get a kind and reminders; `reminder_fired` remembers which reminder was shown
for which occurrence so it shows once.
PDF files anywhere in the vault and the text of each page (derived index: the files stay
authoritative). `hash` decides whether the text is extracted again.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
