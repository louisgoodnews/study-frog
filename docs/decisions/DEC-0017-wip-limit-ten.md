# DEC-0017: The WIP limit is ten in-progress items

- **Status:** superseded by DEC-0021
- **Date:** 2026-12-02
- **Decided by:** owner
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** DEC-0001
- **ADR:** none

## Context
The work-in-progress limit was three in-progress stories, tasks, subtasks and bugs (DEC-0001 kept epics out of the count). With three slots, the board blocks work that could proceed in parallel, and the owner asked for the limit to be raised.

## Options
- Keep the limit at three: the board stays strict, but parallel work waits behind it.
- Raise the limit to ten (chosen): the same count rule and the same check, with more items allowed in progress at once.

## Decision
The limit is ten. Only stories, tasks, subtasks and bugs count toward it; epics still do not (DEC-0001). `scripts/check.sh` fails if more than ten such items are `in_progress`.

## Consequences
- `tools/repo-lint` uses `WIP_LIMIT = 10`; the in-progress heading of `BOARD.md` reads `(n/10)`.
- `CLAUDE.md` and `docs/issues/README.md` state the new limit.
- DEC-0001 is unchanged: it records the epic exclusion as decided at the time.
