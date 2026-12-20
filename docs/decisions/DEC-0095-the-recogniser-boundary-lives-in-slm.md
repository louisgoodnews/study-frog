# DEC-0095: The recogniser boundary lives in studyfrog-slm, not in studyfrog-config

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the research agent AGT-225, by analysis (docs/research/candle-config-layering.md), at the owner's request
  that the research agent decide. The coordinator records it.
- **Items affected:** STORY-0267 (convert handwriting to a reviewed note); DEC-0092 (held branch, to be rewritten)
- **ADR:** ADR 0021 is the place for the structural rule; the coordinator confirms its number when the branch is reworked.

## Question

The held branch `task/story-0267-handwriting` makes `studyfrog-candle` depend on `studyfrog-config`, which the layering
check forbids. Where does the recogniser boundary go, so that the check passes without a new dependency edge?

## Options

- **A. Approve a candle-to-config edge** by ADR and widen the allow-list. Needs a runtime-to-settings edge and an accepted ADR.
- **B. Move the boundary into `studyfrog-slm`**: the recogniser types go to slm, `ModelSpec` and the file list go to candle,
  and the page-collection helpers go to service. The allow-list stays as it is.
- **C. Pass plain values from the service layer into candle.** Drops the typed trait DEC-0091 chose and adds a duplicate error type.

## Decision

Option B.

## Rationale

1. It adds no dependency edge. Candle keeps its existing edge to slm, config stays settings-only (ADR 0007), and
   `scripts/check-deps.sh` stays as written.
2. It repeats a boundary already on main: `SlmRuntime` lives in slm, candle implements it, and the app wires it through
   `studyfrog_slm::models::open_runtime`.
3. It moves types without changing logic, so it carries the least risk. Option C would lose the typed trait.

## Consequences

- The held branch is reworked, not merged as it is. The research doc lists the 14 steps, including the ADR and the
  rewrite of the DEC-0092 layering section.
- The branch commit message says "DEC-0091", but its file is DEC-0092. DEC-0091 on main is a different decision (hint
  familiarity loss). The rework corrects the reference.
- The rework is code work and needs a build wave before it can merge (DEC-0087).
