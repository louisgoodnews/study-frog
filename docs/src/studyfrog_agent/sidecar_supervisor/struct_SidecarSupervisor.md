# `SidecarSupervisor`

- **Kind:** struct
- **Crate:** `studyfrog_agent`
- **Source:** `src/sidecar_supervisor.rs:50`
- **Visibility:** `pub`

## Purpose

Supervisor state machine for a managed local sidecar process.

Holds current process status, last activity timestamp, idle timeout threshold,
and optional child process handle.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
