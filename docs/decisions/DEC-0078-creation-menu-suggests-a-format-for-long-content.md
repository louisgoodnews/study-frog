# DEC-0078: The creation menu suggests the other format when the content is too long

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** owner (the limit: "more than 100 tokens on a card or question"); the direction and the token counting
  are the agent's choice, for the owner to confirm
- **Items affected:** STORY-0329
- **ADR:** none

## Question

STORY-0329 criterion 6 says the creation menu suggests a better-fit format "when the content is too long for the chosen
one".

## Decision

- **Too long** means more than 100 tokens (owner, 2026-12-20) in a card's back or a question's reference answer.
- **Tokens** are counted with the heuristic the prompt budget already uses: one token per four characters, rounded up
  (`studyfrog-service/src/rag_pipeline/tokens.rs`). The core copy is `studyfrog_core::format_fit::token_estimate`.
- **Direction** (agent's choice, to confirm): a card whose back is too long suggests a question; a question whose
  reference answer is too long suggests a card.
- The creation menu shows the suggestion as a note under the answer field. It changes nothing by itself.

## Consequences

- Criterion 6 is built on the card and question editors of the creation menu.
- If the owner wants another direction or limit, change `LONG_ANSWER_TOKENS` or `better_fit_for_long` and this record.
