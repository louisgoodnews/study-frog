---
id: STORY-0333
type: story
title: "Interactive intake for question prompts: the agent asks which answer format, how many questions, topic and source first"
status: done
resolution: completed
priority: high
epic: null
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0328, STORY-0137, STORY-0092]
duplicate_of: null
references: [assets/prompts/questions_single.md, assets/prompts/questions_multiple.md]
commits: []
pull_requests: []
labels: [prompts, ui, ai]
created: 2026-12-19
updated: 2026-12-20
---

# STORY-0333: Interactive intake for question prompts

## User story

As a `learner`, when I start a question prompt in the app and have not said what I need, I want the agent to ask me
first which answer format, how many questions, which topic and which source, so that I do not have to write the whole
request myself.

## Acceptance criteria

- [x] Given the interactive intake is on and the user starts a question prompt, when the agent runs, then it first
      asks an orientation set of questions (answer format, number of questions, topic, source), and it may ask further
      questions of its own when it judges them useful, before it writes any question. The prompt run continues the
      conversation: questions are shown with an answer box (`crates/studyfrog-ui/src/view/agent_prompt_run/ask.rs`),
      answers are reviewed before Send, and at most five answers are allowed before only "Write the file now" remains.
- [x] The orientation set is a text block of its own, so it can be changed without touching the format blocks
      (`assets/prompts/_intake.md`, selected by the `intake` parameter; default Write now).
- [x] A test fixes the orientation text, so a silent change fails the build (`tests/prompts/intake.rs`).
- [x] `CHANGELOG.md` names `STORY-0333` when the story is delivered.

## Notes

- 2026-12-19: the intake is a prompt parameter `intake` (`prompts_meta/params.rs`), like the language parameter.
  Write now is the default, so the one-shot run keeps working. Ask first needs the prompt run to continue the
  conversation: show the assistant's questions, send the user's answers back, and import only the final CSV. That run
  flow is not built yet and needs a design decision (where the answers are typed, and whether the run keeps its state).
- 2026-12-20: the design is `docs/decisions/DEC-0083-multi-turn-prompt-run-for-the-intake.md` (proposed). The run
  already keeps its conversation and has a follow-up path (`ask_to_fix`); the design adds the answer box and treats a
  question as a reply. Three choices need the owner: where answers are typed, the turn limit, and keeping the conversation.
- 2026-12-20: delivered with the recommended choices (DEC-0083 accepted): answers typed in the run panel, five answers,
  the conversation cleared at the next Prepare. Tests: `tests/prompt_run/the_questions_are_answered_and_the_file_is_not_read_again.rs`.
  The full gate was not run before this commit (the owner asked for the commit without it).

- Split out of STORY-0328 on 2026-12-19. STORY-0328 delivered the single-choice and multiple-select prompts, their
  format blocks and the importer round trip.
- The intake is asked by the agent in the app, not by the user in an external chat. It builds on STORY-0137
  (parameter-guided prompts) and the prompt categories of STORY-0092.
- The orientation set is a starting point, not a limit: the agent may ask further questions when it deems that useful.
