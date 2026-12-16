# `http_request`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/mcp_client_io/http.rs:38`
- **Visibility:** `pub`

## Purpose

Send one request over HTTP (with the session the server gave, if any) and read its answer, plain
JSON or server-sent events; also the session id the answer names.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
