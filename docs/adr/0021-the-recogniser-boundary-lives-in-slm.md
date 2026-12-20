# ADR 0021: The recogniser boundary lives in studyfrog-slm

- **Status:** proposed (see DEC-0095; the owner may amend it)
- **Date:** 2026-12-20
- **Decision record:** [DEC-0095](../decisions/DEC-0095-the-recogniser-boundary-lives-in-slm.md)

## Context

The handwriting recogniser (STORY-0267, ADR 0018) is implemented by `studyfrog-candle`, which runs the TrOCR model.
The held branch placed its trait and input form in `studyfrog-config`, so `studyfrog-candle` gained a dependency on
a settings crate. `scripts/check-deps.sh` allows `candle = slm` only, and ADR 0007 keeps `config` for settings files.
Main already has the same shape for the MiniLM runtime: the trait `SlmRuntime` lives in `studyfrog-slm`, candle
implements it, and `app` wires it through `studyfrog_slm::models::open_runtime`.

## Decision

1. The recogniser boundary (`Recogniser`, `RecogniseError`, and the input form `InputLine`, `InputStroke`, `InputPoint`)
   lives in `studyfrog-slm`, module `recogniser`. It is plain data with no settings or ink type.
2. The TrOCR layout (`ModelSpec`, `TROCR_FILES`, `WEIGHTS_FILE`) lives in `studyfrog-candle`, module `trocr::model`.
3. The stroke collection and line grouping live in `studyfrog-service`, module `pdf_recognise`.
4. `studyfrog-candle` depends on `studyfrog-slm` only among the studyfrog crates. `scripts/check-deps.sh` is not changed.

## Consequences

- No new dependency edge. The layering check passes as written, and `config` stays settings-only (ADR 0007).
- `studyfrog-slm` grows by one module, about 60 lines, and its crate doc names the recogniser boundary.
- Code moves without logic change; the `docs/src` pages of the moved items move with them.
- A second recogniser implementation reuses the boundary in `slm` without a new edge.
- Option A (a candle-to-config edge with its own ADR) and option C (plain values, no typed trait) were rejected; see DEC-0095.
