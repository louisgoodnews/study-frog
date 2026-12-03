# `pipe_sse_stream`

- **Kind:** function
- **Crate:** `studyfrog_net`
- **Source:** `src/sidecar_client.rs:150`
- **Visibility:** `pub`

## Purpose

Reads an SSE byte stream from a [`BufRead`] line by line and dispatches [`StreamChunk`] items
over a channel until completion, error, or EOF.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
