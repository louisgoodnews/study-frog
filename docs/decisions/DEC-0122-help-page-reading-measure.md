# DEC-0122: Help code blocks and tables stay at the reading measure, pending the owner's check

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** TASK-0332, DEC-0063, DEC-0069, commit f1bf6a3b
- **ADR:** none.

## Decision

1. Code blocks and tables on the Help page stay in the reading column (about 70 characters), as commit `f1bf6a3b` does. Only the top row and the editor span the window.
2. This is provisional. The owner decides at 1600 px whether wrapped code at about 450 pt is readable enough; if not, code blocks span the window and this record is replaced.

## Consequences

No decision record governed code or tables before this one, so this records the choice. The research found the rest of the app keeps code and tables at the measure or card width.
