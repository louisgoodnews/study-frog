---
id: TASK-0207
type: task
title: "Run a prompt with the connected assistant and an attached file"
status: done
resolution: completed
priority: medium
story: STORY-0077
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [17044a21]
pull_requests: []
labels: [m11, ui, agent]
estimate: 5
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0207: Run a prompt with the connected assistant and an attached file

## Description

The owner tested the 0.3.1 build on 2026-11-03 and listed what to do in 0.4.0: a better Markdown editor, saving and creating, organizing the vault, prompts for AI agents and clearer imports. The owner answered the open questions the same day (recorded below).

The same prompts through StudyFrog's own assistant, including the fix-it round trip.

## Definition of done

- [x] With a connection chosen the user picks a prompt and a file, sees what will be sent, and sends it only after pressing Send, as for PDF pages
- [x] The answer is shown and, where it is in an import layout, can be imported through the preview
- [x] If the import finds problems, a button composes a message with the problems for the assistant and sends it after Send, so the AI can fix its file
- [x] Nothing is sent to a remote provider that is not allowed, as today

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Done as `prompt_run.rs` (state, messages and update), `view/agent_prompt_run.rs`, `exec_prompts.rs` (reads the file, writes the answer's CSV) and `ChatPurpose::Prompt`. Everything is shown first and sent only after Send, for local connections too. Not done: attaching PDF pages (the file must be text; the message says to copy a PDF's text into a .txt file), and the answer is read as CSV only (all six prompts answer in CSV).

Extend the assistant's wiki flow (`agent_run`) with a prompt and an attachment; the attachment's text is read locally (Markdown, text, source and data files, PDF pages) and counted against the context budget; the reply goes through `parse_proposal` or the import preview depending on the prompt.

### Dependencies

TASK-0205, TASK-0206 and TASK-0208.
