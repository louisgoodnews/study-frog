# DEC-0042: On Windows, AMD and Intel graphics are reported as unknown, and the setup screen says so

- **Status:** accepted
- **Date:** 2026-12-06
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the BUG-0068 write-up (Windows GPU probe, step 2)
- **Items affected:** BUG-0068, EPIC-069
- **ADR:** none

## Question

BUG-0068 asks whether the Ollama model-fit audit on Windows should probe AMD and Intel graphics cards, or leave them unknown.

## Decision

1. On Windows, only NVIDIA cards get a video-memory reading, through `nvidia-smi`.
2. AMD and Intel graphics on Windows are reported as **unknown**, and the setup screen says so in words, not as a silent "unknown".
3. No probe is built for AMD or Intel on Windows in this bug.

## Consequences

- The audit cannot judge fit on an AMD or Intel graphics card under Windows. It shows the unknown reason and does not guess.
- A separate probe for AMD and Intel can be opened later, with a test machine that has those cards.
- BUG-0068 stays open until the Windows audit is checked on the reference machine.
