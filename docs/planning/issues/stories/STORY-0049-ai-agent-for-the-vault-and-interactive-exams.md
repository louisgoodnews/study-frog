---
id: STORY-0049
type: story
title: "AI agent for the vault and interactive exams"
status: done
resolution: completed
priority: medium
epic: EPIC-021
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [2995baa3, b517995d, 1b4ba550]
pull_requests: []
labels: [m8, ui]
estimate: 8
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0049: AI agent for the vault and interactive exams

## User story

AI agent for the vault and interactive exams.

## Acceptance criteria

- [x] A local or remote model can read and maintain the vault like an LLM wiki and examine the user in a session

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner reviewed the app again and asked for a knowledge workspace: an item page, images, subjects, reports, an AI agent and more.

### Design Notes

Crates studyfrog-agent (pure protocols, prompts, checks) and studyfrog-net (the only one linking ureq); service::agent and agent_vault; the Assistant screen. Implements ADR 0009. Decided in ADR 0009 (accepted).
