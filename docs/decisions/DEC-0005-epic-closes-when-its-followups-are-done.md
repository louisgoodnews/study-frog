# DEC-0005: An epic closes when its follow-up stories are done

- **Status:** accepted
- **Date:** 2026-11-30
- **Decided by:** owner
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** EPIC-082, STORY-0258, STORY-0259, STORY-0260, STORY-0261
- **ADR:** none

## Context
EPIC-082's Decisions said it stayed reopened until its four follow-up stories were done. The board's rule that a
done epic needs done children was then the only thing keeping it open once they were done.

## Options
- Keep the epic open until someone closes it by hand.
- Close it in the same change that finishes its last follow-up (chosen, applied to EPIC-082 on 2026-12-01).

## Decision
When the last follow-up story of an epic is done and the epic's own acceptance criteria are ticked, the epic is closed
in the same change.

## Consequences
EPIC-082 is done. The board check enforces that a done epic has no open children.
