# DEC-0121: STORY-0270 is backlog, not blocked; owner decisions stay open

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** STORY-0270, GAP-013, DEC-0033, DEC-0043, DEC-0047, DEC-0101
- **ADR:** none.

## Decision

1. STORY-0270 moves from `blocked` to `backlog`. Its `blocked_by` field was empty, and its Resolution text names a gate (the eSpeak-ng data licence) that DEC-0127 (renumbered from DEC-0043) cleared on 2026-12-07.
2. GAP-013 stays resolved by DEC-0033, which records the voice licence as unknown per file with a credit notice before download.
3. Still open for the owner, and not decided here: whether DEC-0033 counts as accepting the voice file's unknown licence for offline product use (STORY-0270 criterion 4); and which governs the eSpeak data licence, DEC-0043 (Apache-2.0) or DEC-0101 item 9 (treat as GPL-3.0-or-later).
4. Two different files are both numbered DEC-0043. One must be renumbered; that is a separate change.

## Consequences

The spike's remaining work is the re-run on the reference machine, the owner's listening check of five WAVs, peak RSS, and the sherpa phoneme-input integration (DEC-0047).
