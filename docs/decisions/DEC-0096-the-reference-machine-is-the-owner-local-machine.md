# DEC-0096: The reference machine is the owner's local machine

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the owner.
- **Items affected:** STORY-0203, EPIC-067, TASK-0386, DEC-0018, DEC-0090 (performance figures)
- **ADR:** none.

## Decision

The reference machine for performance figures and budgets is the owner's local machine, the one this repository is
developed on. Figures measured there are reference figures. Figures measured on any other machine are labelled with
that machine's name.

## Consequences

- Budgets in DEC-0018 and STORY-0203 are measured on this machine once the build exists.
- The earlier open question about the reference machine name is closed.
