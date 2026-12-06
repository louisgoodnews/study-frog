# `parse_windows_memory`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/ollama/audit_parse.rs:46`
- **Visibility:** `pub`

## Purpose

Total and free memory from the PowerShell line `TotalVisibleMemorySize,FreePhysicalMemory` (both
in KiB, as `Win32_OperatingSystem` reports them), returned in bytes.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
