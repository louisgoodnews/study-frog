# DEC-0107: A crop must be at least 8 pixels on each side

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the implementing agent AGT-261 (EPIC-094 slice 2), recorded here by the coordinator.
- **Items affected:** EPIC-094 (image editor, crop)
- **ADR:** none.

## Decision

A crop box is refused when either side is under 8 pixels. A drag that gives a smaller box clears the selection, and the confirm action stays off.

## Reasons

- Smaller crops produce pictures that cannot be read, and they are most often a stray click.
- The value is a convention, not a measurement. The owner may change it.
