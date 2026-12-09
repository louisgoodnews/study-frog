# `parse_mac_displays`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/ollama/audit_mac_parse.rs:16`
- **Visibility:** `pub`

## Purpose

Parse `system_profiler SPDisplaysDataType -json` into [`GpuInfo`] entries.

Apple Silicon GPUs (and shared-memory integrated GPUs without discrete VRAM) are marked
`shared: true` with `vram_total: None` so the fit rule uses system memory rather than
separate video memory.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
