# `compile_prompt`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/prompt_compile.rs:17`
- **Visibility:** `pub`

## Purpose

The prompt text of a graph. `file_name` is the attached file; its type picks the branch of each condition. With no
file, `choose` gives the port (0 or 1) taken by the condition with the id it is passed, or `None` when unpicked,
which is `GraphError::BranchNeeded`. The graph is checked first, including that each library id is a library prompt.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
