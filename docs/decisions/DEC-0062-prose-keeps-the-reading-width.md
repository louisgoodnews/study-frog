# DEC-0062: Prose keeps the reading width; only cards and panels widen

- **Status:** accepted
- **Date:** 2026-12-11
- **Decided by:** the owner, through the coordinator's brief for TASK-0331
- **Items affected:** TASK-0331 (Settings), TASK-0330 (Prompts) and TASK-0332 (Help), which need the same decision
- **ADR:** none (a layout rule, not an architecture change)

## Question

Several screens have panels that should span the window's width (TASK-0323, TASK-0324). Plain prose inside those
panels would then run across the whole window, past a comfortable line length. Which part widens?

## Decision

Only cards and panels widen. Paragraphs, descriptions and intro sentences keep the reading measure
(`typo::measure`, 70 characters). In the Settings tabs, `home_hero::card_spanning` gives each card the row's width,
`home_hero::measured` limits the card's content to the reading measure, and `home_hero::prose` does the same for
tab-level prose.

## Rationale

Panels are the containers a user scans across a wide window. Lines of prose longer than the measure are harder to read,
and the spec already sets the reading column for body text (`docs/specs/ui-colour-and-type.md`).
