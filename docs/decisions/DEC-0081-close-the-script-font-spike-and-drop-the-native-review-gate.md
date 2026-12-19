# DEC-0081: Close the script-font spike; split out the reference measurement; native review is not a closing gate

- **Status:** accepted
- **Date:** 2026-12-19
- **Decided by:** the owner (Louis), in chat
- **Items affected:** TASK-0374, TASK-0386 (new), EPIC-087, STORY-0274 to STORY-0318
- **ADR:** none

## Question

TASK-0374 has one open box: the binary-size and start-up-memory measurement on the reference machine, which only the
owner can run. Should the spike stay `in-progress` until then? Separately, the localization stories require a native
speaker review before they close, and no native speaker is available. Is that review still a closing gate?

## Decision

1. TASK-0374 is closed as completed. Its recommendations stand (`docs/research/bidi-and-script-fonts-spike.md`). The
   reference-machine measurement moves to a new task, TASK-0386.
2. A native-speaker review is not required to close a localization story. Bugs found in the translations are filed as
   GitHub issues when they are reported, and fixed then.

## Consequences

- The localization stories can close once their languages are in the catalogue and checked in the app, without
  native review.
- Non-Latin stories still wait for the reorder pass (the spike recommends building it as our code before any
  mixed-direction story).
