# DEC-0069: Help cards span the row, prose stays at the reading measure, and the scroll content is inset

- **Status:** accepted
- **Date:** 2026-12-15
- **Decided by:** owner, from the research result of AGT-113 (TASK-0332)
- **Items affected:** TASK-0332
- **ADR:** none

## Question

The Help tree cards and page panels are narrower than the Settings panels, and the content runs under the floating
scrollbar when it is hovered. Options: match Settings (span, no inset); cards span, prose stays at the reading measure, and
the scroll content is inset by the card padding; or everything spans, including prose.

## Decision

Option 2. Tree cards use `card_spanning`, page panels span the row, and prose stays in `kit::reading` at the 70-character
measure (DEC-0063 option a). Both scroll contents get a left and right inset of `rhythm_of(ui).card`, which is 20 pt at the
default density. The inset is a design token, not a new magic number. The owner confirmed that Help prose stays at the measure.

## Consequences

- `help_tree.rs` (90 lines) changes its three cards to `card_spanning`.
- `help.rs` (196 lines, at its baseline) wraps `kit::reading` in a frame with the margin. Its net line count must not grow.
- `kit::reading`, `theme_apply.rs` and `docs/specs/ui-colour-and-type.md` stay unchanged.
- Verify with a headless width check at 1200 and 1600 px, and hover screenshots at 390 and 1600 px.
