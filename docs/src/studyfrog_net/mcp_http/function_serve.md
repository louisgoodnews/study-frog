# `serve`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/mcp_http.rs:165`
- **Visibility:** `pub`

## Purpose

Accept connections one after another (the vault is used by one request at a time), until
`limit` connections were served (`None`: forever).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
