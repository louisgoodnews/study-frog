# DEC-0094: The handwriting model is pinned to the German TrOCR revision f43d88

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the coordinator, on the research of AGT-220 (docs/research/handwriting-model-pin.md), with the owner's
  acceptance of the model folder and SHA-256 approach.
- **Items affected:** STORY-0267 (convert handwriting to a reviewed note); DEC-0090 (measure the German TrOCR fine-tune)
- **ADR:** none. Configuration values only.

## Decision

- Model: `fhswf/TrOCR_german_handwritten`, licence afl-3.0.
- Revision: `f43d8831af99105e9dbb718fcfc8373c0010174d` (head of main, 2024-06-18).
- Folder: `<app_home>/models/handwriting/trocr-german-handwritten/`.
- Weights: `model.safetensors`, 2,232,985,336 bytes, SHA-256
  `de633614afb8b25f625c7c9d8596e33cb6eb71a4854bd5e3d1acd767483f5bae`.
- Download: nine files, 2,236,356,345 bytes in total. The download still needs the owner's click (DEC-0090).

## Open

- The SHA-256 of the eight small files is not published by the hub (git blob ids only). They stay blank until
  computed from a verified download.
- The dataset `fhswf/german_handwriting` has no stated licence, and the base model's licence was not checked.
  This must be checked before the model is used in a release.
- Whether all nine files are needed depends on the loader, which AGT-220 did not read.
