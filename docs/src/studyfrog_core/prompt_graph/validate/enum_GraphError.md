# `GraphError`

- **Kind:** enum
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/validate.rs:13`
- **Visibility:** `pub`

## Purpose

A fault in a prompt graph. Each variant names the node or edge at fault. It carries ids, not text, so the UI can word it from the catalogue.

## Errors

The variants are `EmptyId`, `DuplicateId`, `UnknownNode`, `UnknownPort`, `IncompatiblePorts`, `InputTaken`, `Cycle`, `UnknownLibraryPrompt`, `ConditionNeedsRule`, `RuleOnNonCondition`, `NoTrigger`, `Unreachable`, `UnknownOption` (a library choice the library does not offer) and `BranchNeeded` (a condition with no file and no picked branch).

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
