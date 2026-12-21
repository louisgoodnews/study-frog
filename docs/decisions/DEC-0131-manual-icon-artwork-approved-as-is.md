# DEC-0131: The kawaii icon and favicon artwork is approved as is

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner, accepting the decision agent's proposal (brief: STORY-0331-decision.md)
- **Research:** DEC-0065; `xmllint` passes for the three SVGs; PNG sizes 16, 24, 32, 48 and 256; the navbar and window icon
  wiring (commit a13c934d)
- **Items affected:** STORY-0331 (criterion 6)
- **ADR:** none

## Question

Is the breviceps-macrops icon and favicon artwork approved for merge (DEC-0065, criterion 6)?

## Decision

The artwork is approved as is, with no code change. The owner's visual check of the 16 px favicon and the live navbar is still
to be done, and the owner closes STORY-0331 after it.

## Consequences

- The licence reading is still open: `Cargo.toml` says MIT OR Apache-2.0, and GPL-3.0 or later applies only to the eSpeak-ng
  data. The owner is to confirm which licence applies to the artwork and the project.
- Rasters were not regenerated here, because `rsvg-convert` is not installed on this machine.
