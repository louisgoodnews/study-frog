# `connections_group`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/agent_ui/calls.rs:8`
- **Visibility:** `pub(super)`

## Purpose

Connections, their test and the Ollama and MCP panels, and the proposal's result when it is applied.
The test, Ollama and MCP steps call their modules by value and stay here; the connection steps are
applied in place by [`connections_apply`].

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
