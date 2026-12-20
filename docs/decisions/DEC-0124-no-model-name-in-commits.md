# DEC-0124: No model name in commit messages; no Co-Authored-By trailer for the model

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** CLAUDE.md commit rules, docs/rules/git.md, DEC-0116 commits
- **ADR:** none.

## Decision

1. Commits made in this repository carry no model name. The `Co-Authored-By: Claude Haiku 5.5` trailer is not added.
2. This keeps the session's standing instruction, which forbids model identifiers in commits. No written project rule requires or forbids the trailer (research R3), so the standing instruction decides.
3. The `Refs: TASK-xxxx` footer remains required.
4. Commits already made with the trailer (92 on main, and TASK-0370's commit before its amend) are not rewritten.

## Consequences

The owner may decide to add attribution. Open questions if so: whether it must name the model, whether to keep the session-URL line, and whether squash merges keep it.
