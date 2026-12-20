# DEC-0110: Accept the EPIC-095 owner questions Q1 to Q6

- **Status:** accepted (2026-12-20), on the owner's instruction: "I have no expertise in any of the question's matters, so deploy research agents that should make an informed proposal and we'll accept that right away."
- **Date:** 2026-12-20
- **Decided by:** the owner, accepting the proposals of research agent AGT-264. Recorded by the coordinator.
- **Items affected:** EPIC-095 (slices 3, 5 and 6), DEC-0106 (confirmed, not changed)
- **Research:** `RESEARCH-epic-095-owner-questions.md` (draft in the AGT-264 worktree).
- **ADR:** none.

## Decision

| Q | Accepted |
|---|----------|
| Q1 port rules | Keep the Source and Text port table. A condition holds a closed-list rule. An unreachable node is an error. |
| Q2 saved-prompt format | TOML, as built. A saved prompt is configuration. |
| Q3 location | Application home, one file per prompt. A `.md` export into the vault on request, in slice 6. |
| Q4 run semantics | One compiled prompt text, sent once through the existing prompt run. No chain of model calls in version 2.0. |
| Q5 condition | A rule on the file's type from a closed list. The user picks the branch only when there is no file. |
| Q6 editor placement | A Library and Builder switch inside the Prompts screen. The builder sits outside the screen's scroll area. |

## Consequences

- DEC-0106 already held these decisions; this entry records the owner's acceptance.
- Slice 5 (run from the Prompts tab and the assistant) and slice 6 (save, open, rename, delete, export) are unblocked.
- The owner's preferences were not recorded in DEC-0106. This acceptance is the first record of the owner's choice.
