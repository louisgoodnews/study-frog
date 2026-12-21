# DEC-0126: The eSpeak-ng data is GPL-3.0-or-later, so the German Piper path is a no-go

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner
- **Research:** DEC-0127 (the 7 December Apache reading, renumbered from DEC-0043, now reversed), DEC-0101 (the compliance treatment as GPL-3.0-or-later)
- **Items affected:** STORY-0270 (criterion 2), EPIC-083, DEC-0127, DEC-0101
- **ADR:** none

## Question

Is the eSpeak-ng data that the German Piper path loads Apache-2.0, as DEC-0127 (7 December, renumbered from DEC-0043) accepted, or GPL-3.0-or-later, as DEC-0101 treats it for compliance?

## Decision

1. The eSpeak-ng data that the German path loads is **GPL-3.0-or-later**.
2. Under STORY-0270 criterion 2, the German Piper path is a **no-go**. No German voice file is downloaded through that path.
3. The 7 December Apache reading in DEC-0127 is reversed, as its Consequences provide for.

## Consequences

- STORY-0270 stays `backlog` and is recorded as a no-go for the German path.
- The duplicate DEC-0043 number is resolved: the 7 December record is now DEC-0127. The 6 December record keeps DEC-0043.
