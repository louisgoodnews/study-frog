# DEC-0100: No cloud handwriting recognition for 1.0.0

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the research agent AGT-232 (docs/research/story-0268-cloud-handwriting-decision.md), at the owner's request that research agents decide.
- **Items affected:** STORY-0268 (closed as wont-do); STORY-0267 (local recognition stays the path); EPIC-084
- **ADR:** none now. Reopening needs an amendment of ADR 0009 for image input.

## Decision

Opt-in cloud handwriting recognition is not implemented for 1.0.0. STORY-0268 is closed as wont-do.

## Reasons

- The story allows only providers the assistant already accepts. None of them accepts ink or images: the provider wire is text chat only, and the agent crate has no image input (ADR 0009, docs/specs/agent.md).
- The services that would accept ink (cloud OCR) are new providers, and at least one publishes no retention terms, so the provider rules cannot be met.
- The rules do not forbid cloud outright. The local recogniser (DEC-0090) is the path for 1.0.0.

## Consequences

- Reopening needs an ADR 0009 amendment for image input and a measured local baseline first.
- Recorded for the owner: ADR 0009 names the protocol `openai-compatible` while docs/specs/agent.md names it `openai`, and the spec lists Gemini and DeepSeek, which the protocol list omits. Both need a separate decision.
