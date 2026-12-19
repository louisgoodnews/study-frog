---
id: STORY-0328
type: story
title: "Question prompts for each answer format, built from standard prompt blocks, with an interactive intake"
status: done
resolution: completed
priority: high
epic: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-072, STORY-0220, STORY-0223, STORY-0137, STORY-0092, EPIC-095]
duplicate_of: null
references: [assets/prompts/questions.md]
commits: []
pull_requests: []
labels: [prompts, ui, ai]
created: 2026-12-15
updated: 2026-12-19
---

# STORY-0328: Question prompts for each answer format, built from standard prompt blocks, with an interactive intake

## User story

As a `learner`, I want the question-creation prompt to make single-choice and multiple-select questions as well
as open ones, so that I can practise the formats I meet in exams, and I want the prompt to ask me what I need when
I have not said it, so that I do not have to write the whole request myself.

## Acceptance criteria

- [x] Given the prompt library, when a question prompt is assembled, then it is built from standard blocks (role,
      source, output format, answer format, rules, self-check), and each answer format has its own block: open
      question, single choice and multiple select.
- [x] Given the single-choice format, when the prompt runs, then each row uses the choice syntax of STORY-0220 with
      exactly one correct option, and the answer names it.
- [x] Given the multiple-select format, when the prompt runs, then each row uses the choice syntax with one or more
      correct options, and the answer names every correct one.
- [x] Given the open-question format, when the prompt runs, then it produces the same CSV columns as the current prompt
      (`stack,kind,title,front,back,tags`), and the existing prompt tests still pass.
- [x] Given a single-choice or multiple-select row in the CSV, when it is imported, then it becomes a question of that
      answer type in the stack (round-trip test through the question importer).
- [ ] (moved to STORY-0333) Given the interactive intake is on and the user starts a question prompt, when the agent runs, then it first
      asks an orientation set of questions (answer format, number of questions, topic, source), and it may ask further
      questions of its own when it judges them useful, before it writes any question.
- [x] Given a format change, when the prompt is assembled, then a test fixes the text for each format
      (open, single, multiple) so a silent change fails the build.
- [x] Given the user-visible change, when the story is delivered, then `CHANGELOG.md` names `STORY-0328`.

## Notes

- Today's prompt is `assets/prompts/questions.md`. It asks only for `kind` `question` with an open model answer, so
  no choice question can be made from it. The choice formats already exist as item types (EPIC-072, STORY-0220,
  STORY-0223), so this story adds the prompts for them, not the item types.
- The interactive intake builds on STORY-0137 (parameter-guided prompts) and the prompt categories of STORY-0092;
  both are done. The intake is asked by the agent in the app, not by the user in an external chat.
- The intake starts from an orientation set of questions that the owner supplied: answer format, number of
  questions, topic and source. The agent is encouraged to ask further questions when it deems that a good idea,
  so the set is a starting point and not a limit. The orientation set is a block of its own, so it can be changed
  without touching the format blocks.
- The visual editor for building prompts from these blocks is EPIC-095 (lower priority, planned for v2.0).

## Resolution

Delivered 2026-12-19: `assets/prompts/questions_single.md` and `questions_multiple.md` with their own format text, the shared blocks `_layout_choice.md` and `_answer_choice.md` (seven columns with `answer_type`), the choice examples read by the importer and by `parse_choice` (`tests/prompts/choice_examples.rs`), and the open prompt unchanged. The interactive intake (criterion 6) is split out as STORY-0333.
