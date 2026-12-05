# DEC-0033: Piper voice licence is recorded as unknown per file, with a credit notice before download

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the Piper licence research of 2026-12-05 (sources in the table below)
- **Items affected:** GAP-013, STORY-0270, TASK-0337, DEC-0030, DEC-0032
- **ADR:** none

## Question

The Piper German voice `de_DE-thorsten-medium` has two licence statements: CC0 on its model card and MIT on the
repository. Which licence StudyFrog records, and what the user sees before the download?

## Findings

| Source | Stated licence | Note |
|---|---|---|
| `rhasspy/piper-voices`, `de/de_DE/thorsten/medium/MODEL_CARD` | CC0 for the **dataset** | The voice model itself has no stated licence |
| `rhasspy/piper-voices` repository | MIT (repository tag) | Repository-level, not per file |
| `rhasspy/piper` `LICENSE.md` | MIT (Copyright 2022 Michael Hansen) | Covers the program only |
| Thorsten-Voice dataset (`thorstenMueller/Thorsten-Voice`, Zenodo 7265581) | CC0-1.0 | The author asks for citation; not a condition |

The CC0 line describes the training data, not the voice file. Nothing primary states a licence for the `.onnx` file.

## Decision

1. StudyFrog records the voice file's licence as **unknown per file**. Upstream publishes the repository under MIT,
   and the training data is CC0-1.0.
2. Before the download, the app shows a credit notice: the voice was trained on the Thorsten-Voice dataset by
   Thorsten Müller (CC0-1.0), and Piper (rhasspy, MIT) is the software that runs it. The notice links to both sources.
3. The download may proceed on this basis.

## Consequences

- ATTRIBUTIONS.md states the voice licence as unknown per file, with the two upstream statements, and no longer
  calls the licence in conflict.
- If StudyFrog later needs a definitive licence for the `.onnx` file, the upstream maintainer is the only source
  that can settle it. That is an open item.
- GAP-013 is resolved by this decision. TASK-0337 is no longer blocked by it.
