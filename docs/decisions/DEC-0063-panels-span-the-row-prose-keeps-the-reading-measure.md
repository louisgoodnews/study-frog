# DEC-0063: Panels and cards span the row; prose keeps the reading measure

- **Status:** accepted
- **Date:** 2026-12-14
- **Decided by:** COORD; the owner may override it, which would amend `docs/specs/ui-colour-and-type.md`
- **Research:** `docs/research/ui-layout-open-problems.md`, sections "Constraints that shape the fixes", TASK-0330 and
  TASK-0331 (recommendation (a))
- **Items affected:** TASK-0330, TASK-0331
- **ADR:** none

## Question

TASK-0330 (Prompts) and TASK-0331 (Settings) ask the panels to expand in X. The panels hold prose, and
`docs/specs/ui-colour-and-type.md` says prose is never wider than the reading measure (`typo::measure`, about 70
characters). Does the prose expand with the panels?

## Options

1. **(a) Panels and cards span the row; prose stays at the reading measure.** The cards and the search card use
   `spanning_frame` or `card_spanning`; intro lines and long prompt or help texts stay inside `kit::reading`. No spec
   change.
2. **(b) Everything spans the row.** Simplest code; prose runs past the measure, so the spec must be amended.

## Decision

Option (a): it gives the owner the full-width panels the tasks ask for and keeps the written type rule.

## Rationale

The research recommends (a) for both tasks. The spec rule exists for readability, and nothing in the tasks asks for
wider prose: they ask for panels. Option (b) can still be chosen later by amending the spec, without undoing (a)'s
panel changes.

## Consequences

- TASK-0330 and TASK-0331 are built under option (a). Short labels and controls in a card may use the card's width;
  sentences and paragraphs stay inside `kit::reading`.
- TASK-0332 (Help) is not covered: its padding question is still open, and it is not deployed in this run.
