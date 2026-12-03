# `parse_nvidia_smi`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/ollama/audit_parse.rs:46`
- **Visibility:** `pub`

## Purpose

Lines of `nvidia-smi --query-gpu=name,memory.total,memory.free --format=csv,noheader,nounits`:
the name, then the total and the free video memory in MiB.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
