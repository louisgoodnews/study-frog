---
id: EPIC-095
type: epic
title: "Node-based visual prompt editor built from the prompt library"
status: backlog
resolution: null
priority: low
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0328, EPIC-042, STORY-0092, STORY-0137]
duplicate_of: null
references: [assets/prompts/]
commits: []
pull_requests: []
labels: [prompts, ui, v2]
created: 2026-12-15
updated: 2026-12-15
---

# EPIC-095: Node-based visual prompt editor built from the prompt library

## Outcome

A learner builds and changes prompts in a node-based visual editor, without editing prompt text by hand. Each
prompt is a graph of nodes. A node is either a template from the StudyFrog library or a blank node in which the user
writes their own text. The finished prompt can be saved in StudyFrog under a name, exported as a Markdown file, and
passed directly to the model of the assistant or agent mode. Planned for the v2.0 release. It is lower priority than
STORY-0328, which makes the built-in prompts complete.

## Node types

- **Trigger:** what starts the prompt (for example the file or topic the user gives).
- **Action:** what the model is asked to do (for example write questions, summarise, explain).
- **Condition:** a rule that decides which branch runs (for example "if the source is code").
- **Task:** a step with its own output format (for example a CSV of questions, or a note).

The list is a starting set. A node type is added by one block of its own, not by changing the editor.

## Acceptance criteria

- [ ] A user can add nodes of each type (trigger, action, condition, task) and connect them into a graph.
- [ ] Each node is either a template from the StudyFrog library (see STORY-0328) or a blank node.
- [ ] In a blank node the user types their own text. On save it is formatted as Markdown automatically.
- [ ] A user can save the graph in StudyFrog under a name, and open, rename and delete saved prompts.
- [ ] A user can export a saved prompt as a `.md` file.
- [ ] A saved prompt can be passed directly to the model of the assistant or agent mode, from the Prompts tab and
      from the assistant.
- [ ] For the same nodes, the editor produces the same prompt text as the library's own prompt.
- [ ] A saved prompt can be changed and deleted without touching the built-in prompts.

## Resolution

When closed: what was delivered. When dropped: why the work is no longer wanted.

## Notes

- Depends on STORY-0328, which defines the template blocks the library nodes use. The editor adds the interface, not
  new prompt content.
- Builds on the prompt categories and parameterised execution of STORY-0092 and the interactive prompts of EPIC-042.
- The Markdown formatting of blank nodes is applied on save, so the saved and exported text is always valid Markdown.
- Milestone: none yet. Put it into the v2.0 milestone once that milestone exists.
