---
id: TASK-0120
type: task
title: "Cards and questions from highlighted passages, with the assistant's help"
status: done
resolution: completed
priority: medium
story: STORY-0054
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [24df92f9]
pull_requests: []
labels: [m9, pdf]
estimate: 5
created: 2026-10-31
updated: 2026-11-13
---

# TASK-0120: Cards and questions from highlighted passages, with the assistant's help

## Description

The owner asked for PDF support on 2026-10-31: PDF files are integral to how StudyFrog is used, but today it cannot open them.

Builds on the assistant's proposal format; adds a page range to the context.

## Definition of done

- [x] A highlighted passage can become a card or a question with the source link filled in
- [x] The assistant can propose cards and questions from chosen pages; each is checked and accepted one by one as in ADR 0009, and the text sent is shown first
- [x] Items made this way keep the page link and show it while rehearsing as a small "source" link

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

A remote model receives the page text, so the consent screen names the document and the page count.

### Dependencies

TASK-0114, TASK-0117 and the assistant (STORY-0049).
