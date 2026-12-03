# `send`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/lib.rs:36`
- **Visibility:** `pub`

## Purpose

POST the request and return the answer, whatever its status. An error is a sentence for the user;
it names the address but never the headers, so an API key cannot leak into a message.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
