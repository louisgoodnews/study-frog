# DEC-0128: Pen pressure is ignored in v1, and no pressure field is reserved

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner, accepting the decision agent's proposal (brief: STORY-0263-decisions.md)
- **Research:** DEC-0007 Q2 (accepted, revised here); `pdf_ink.rs` point format; egui `Event::Touch.force`
- **Items affected:** STORY-0263 (Open Question 2), STORY-0264, DEC-0007
- **ADR:** none

## Question

Does pen pressure change stroke width, or is it recorded and ignored? DEC-0007 Q2 said "ignore for v1, and reserve an
optional pressure field in the point schema".

## Decision

1. Pen pressure is ignored in v1. Stroke width is fixed.
2. No pressure field is reserved in the point schema. The built format is `[x, y]` or `[x, y, ms]`, and nothing reads a
   pressure value. DEC-0007 Q2 is revised to match.

## Consequences

- Nothing is lost: no pen input is produced, and the recogniser uses a fixed pen radius.
- A later pen path would add a field and a format version. The pen path itself is DEC-0010's concern.
