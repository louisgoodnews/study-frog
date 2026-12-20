# DEC-0083: A multi-turn prompt run for the intake: answers go back on the same conversation, each one reviewed before Send

- **Status:** accepted (2026-12-20: the owner accepted the recommendations A, B and C)
- **Date:** 2026-12-20
- **Decided by:** the agent, for owner review (the owner asked for the design; the choices below need the owner)
- **Items affected:** STORY-0333, STORY-0328
- **ADR:** none (this extends the prompt run; it does not change the architecture)

## Question

With "Ask first" chosen, the assistant answers with its four orientation questions. The prompt run reads one reply and
fails on a reply with no CSV block ("The answer holds no CSV block to import."), so the learner cannot answer, and the
intake never reaches the file. How does the run continue the conversation?

## What exists

- `PromptRun.convo` already keeps the conversation: the first message carries the prompt and the attached file, and
  each reply is pushed on it (`prompt_run/flow.rs`, `replied`).
- A follow-up on the same conversation already exists: `ask_to_fix` (`prompt_run/reply.rs`) builds
  `convo + the problems`, sets `outgoing`, and the screen shows it for review before Send.
- Every send is reviewed first (`outgoing` shown with Send and Cancel), and `may_send` checks the connection.
- The file is read once, in `prepared`; a follow-up does not read it again.

So the mechanics exist. What is missing is the answer box and a reply that asks a question instead of giving a CSV.

## Proposed design

1. **A question is a reply, not an error.** `import_reply` keeps its CSV and PROBLEM branches. A reply with neither is
   shown as "The assistant's questions" (not as a failure). The answer box and "Send answer" appear under it.
2. **The learner's answer is a follow-up.** A new message `PromptRunMsg::Answer` carries the text of the box. It appends
   a user message to `convo`, sets `outgoing = convo`, and the screen shows the exact message for review, as `ask_to_fix`
   does. Nothing is sent until Send is pressed.
3. **The loop.** Each reply is handled the same way: a CSV goes to the import preview, a PROBLEM is shown, a question
   gets the answer box again. The file is never read again; it is already in the first message.
4. **A way out.** A "Write the file now" button sends "Write the file now with what you have" as a follow-up, so the
   learner can stop answering questions at any point.
5. **Reset.** `prepared` clears `convo` as it does today, so a new prompt or file starts a new conversation. Leaving the
   screen keeps the conversation until the next Prepare.
6. **Consent and privacy.** Each follow-up goes through the same review and `may_send` as the first message. The
   learner's answers are text the learner typed on this computer, shown before they are sent.

Files touched: `prompt_run/types.rs` (the `Answer` message, the draft text), `prompt_run/flow.rs` (an `answer` step),
`prompt_run/reply.rs` (questions are not failures, the write-now follow-up), `view/agent_prompt_run/answer.rs` (the box).
Each stays under 150 lines.

## Choices for the owner

- **A. Where the answers are typed.** (recommended) In the prompt run panel, next to the reply, reusing the review and
  Send steps. Or in the Assistant chat screen, which would need a second conversation path.
- **B. Turn limit.** (recommended) Five answer rounds, then the "Write the file now" button is the only action. Or no
  limit.
- **C. Keeping the conversation after leaving the screen.** (recommended) No: it clears at the next Prepare, as now. Or yes,
  so a learner can come back to an unfinished intake.

## Tests (for the implementation)

- A reply with no CSV and no PROBLEM stays on the screen as questions and is not a failure.
- An answer appends one user message after the first message, and `outgoing` holds the whole conversation.
- The file is not read again on a follow-up (the read count stays at one).
- A CSV reply after the answers goes to the import; the turn limit stops further answers.
- The fake connection and the fake reply used by the existing prompt run tests can drive these.

## Consequences

- The intake works in the one-shot run without a new screen.
- The conversation can grow with the file size: each follow-up sends the file again. The 60,000 character limit on the
  attached file (`ATTACH_LIMIT`) bounds it; a learner with a long file should use a short one for the intake.
- The "Ask first" option is still hidden behind a parameter, so the default run is unchanged.
