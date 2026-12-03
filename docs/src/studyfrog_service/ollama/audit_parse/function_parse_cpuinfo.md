# `parse_cpuinfo`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/ollama/audit_parse.rs:10`
- **Visibility:** `pub`

## Purpose

The processor from `/proc/cpuinfo`. The model and the instruction sets come from the first
processor's lines; the core count is the number of processors listed.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
