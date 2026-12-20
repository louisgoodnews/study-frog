# DEC-0099: The handwriting budget is 60 s per 20-line page, and the sample is six writers with one page each

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the research agent AGT-227 (docs/research/dec-0018-budget-and-sample-decision.md), at the owner's request
  that the research agent decide. The owner's reference machine is set by DEC-0096.
- **Items affected:** STORY-0263 (criterion 2), STORY-0267, DEC-0018 (budget placeholder and sample plan), DEC-0090
- **ADR:** none.

## Decision

- **Budget:** 60 s wall clock per 20-line page on the reference machine (the owner's local machine, DEC-0096), run in the
  background with progress and cancel, median of three runs. This value is a rule-set threshold (DEC-0006), not a
  measured figure. If the German model misses it, the manual-entry fallback of DEC-0090 applies.
- **Sample set:** six writers (the owner and five others), one page of about ten lines each, the same owner-written
  reference text per language. The gate input is pen strokes from a pen-capable device; paper scans are secondary and
  have no gate.
- **Error bar:** unchanged. CER 8 % and WER 20 %, pooled per language, case-sensitive with NFC normalisation.
- **Storage:** git keeps only the neutral reference texts and a pseudonym manifest (W1 to W6, style, pointer type, date,
  character count, SHA-256) under `docs/benchmarks/`. Raw strokes, scans, consent notes and the pseudonym key stay in an
  owner-only folder outside git.

## Consequences

- DEC-0018's placeholder budget is replaced by the 60 s figure above.
- Six writers with one page each give a tighter interval than four with two pages for the same effort.
- The arithmetic in the research note suggests the large model may miss 60 s on this machine. That would be a measured
  result, not a decision change.
