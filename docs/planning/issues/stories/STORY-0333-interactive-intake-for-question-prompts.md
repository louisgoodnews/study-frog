---
id: STORY-0333
type: story
title: "Interactive intake for question prompts: the agent asks which answer format, how many questions, topic and source first"
status: backlog
resolution: null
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
updated: 2026-12-19
---

# STORY-0333: Interactive intake for question prompts

## User story

As a `learner`, when I start a question prompt in the app and have not said what I need, I want the agent to ask me
first which answer format, how many questions, which topic and which source, so that I do not have to write the whole
request myself.

## Acceptance criteria

- [ ] Given the interactive intake is on and the user starts a question prompt, when the agent runs, then it first
      asks an orientation set of questions (answer format, number of questions, topic, source), and it may ask further
      questions of its own when it judges them useful, before it writes any question.
- [ ] The orientation set is a text block of its own, so it can be changed without touching the format blocks.
- [ ] A test fixes the orientation text, so a silent change fails the build.
- [ ] `CHANGELOG.md` names `STORY-0333` when the story is delivered.

## Notes

- Split out of STORY-0328 on 2026-12-19. STORY-0328 delivered the single-choice and multiple-select prompts, their
  format blocks and the importer round trip.
- The intake is asked by the agent in the app, not by the user in an external chat. It builds on STORY-0137
  (parameter-guided prompts) and the prompt categories of STORY-0092.
- The orientation set is a starting point, not a limit: the agent may ask further questions when it deems that useful.
