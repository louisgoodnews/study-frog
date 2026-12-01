# Decisions

Records of decisions made for this project. Architecture decisions stay in [`docs/adr/`](../adr/); this folder records
owner decisions on process, scope, tests, research and product, and any open decision once it is proposed and
then taken.

Each record is `DEC-NNNN-<slug>.md` with this front matter and sections:

```yaml
---
id: DEC-0001
title: "..."
status: proposed        # proposed | accepted | superseded
date: 2026-12-01
decided_by: owner       # or: pending
related: [STORY-0203]   # issue ids affected
---
```

Sections: **Context**, **Options** (each with its cost and evidence), **Decision**, **Consequences**.
A proposal written by a research agent starts as `proposed`; only the owner moves it to `accepted`.
