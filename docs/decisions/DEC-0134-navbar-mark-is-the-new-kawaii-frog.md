# DEC-0134: The navbar mark is the new kawaii frog

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner (the navbar screenshot showed the old mark)
- **Research:** DEC-0132 (the new icon and favicon)
- **Items affected:** STORY-0331, DEC-0132 (item 3 of its decision is replaced)
- **ADR:** none

## Question

The top bar's logo still showed the earlier green frog, so the new icon was not visible in the app. Which artwork is the
navbar mark?

## Decision

1. The navbar mark is the new kawaii frog drawing from DEC-0132, drawn at 24 px as `packaging/studyfrog-brand-24.png`.
   `packaging/studyfrog-brand.svg` holds the same drawing.
2. DEC-0132 item 3 ("the navbar mascot is unchanged") is replaced by this decision.

## Consequences

- The 24 px mark is a downscale of the 512 px drawing, so fine details such as the glasses are small. The owner is to
  check it in the running navbar.
- The earlier green mark is no longer packaged.
