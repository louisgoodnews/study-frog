---
id: STORY-0254
type: story
title: "Generate a layman-interpretable analysis report from an Assistant prompt"
status: done
resolution: completed
priority: medium
epic: EPIC-030
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [58120f4c, 8c8d994c, e891a6c2, 18571378]
pull_requests: []
labels: [m14, agent, report, service, ui]
estimate: 5
created: 2026-11-28
updated: 2026-11-28
---

# STORY-0254: Generate a layman-interpretable analysis report from an Assistant prompt

## User story

Add a grounded, plain-language learning analysis prompt and report flow in the Assistant:
1. **Grounded Plain-Language Context Builder (`studyfrog-service`, `studyfrog-report`)**:
   - Aggregate a concise snapshot of the user's current metrics (due load, 7/30-day accuracy & streak, retention vs. target, top struggling stacks/leeches, exam readiness, and calibration/diary trends) into a structured, human-readable summary block.
   - Build a system/user prompt instructing the Assistant to explain what the numbers mean in everyday language, highlight what is going well, call out 1–3 concrete bottlenecks, and suggest practical next actions—without quoting raw FSRS jargon unexplained.
2. **Assistant Prompt & One-Click Action (`studyfrog-ui`)**:
   - Add a dedicated prompt template (e.g. **"Plain-language study analysis"**) in the Assistant prompt library and/or a quick action button in Reports/Assistant.
   - Support both running directly against the configured model (SLM/LLM) and copying the grounded prompt for external AI chat when no model is configured.
3. **Readable Output & Optional Save**:
   - Render the resulting analysis with clean Markdown formatting and allow saving it as a vault Note.

## Acceptance criteria

- [x] Users can trigger a plain-language (`Explain my progress / analysis`) action or prompt in the Assistant that summarizes their current StudyFrog reports, retention, workload, and weak spots
- [x] Technical metrics (FSRS stability/difficulty, retention %, leechness, calibration, exam readiness, or bio/diary trends) are translated into clear, jargon-free takeaways and concrete next steps
- [x] The prompt grounds the Assistant strictly in real local vault metrics computed by `studyfrog-report`/`studyfrog-service` without inventing numbers, and works both with a connected local/remote model and as a copyable prompt
- [x] The generated analysis report renders cleanly in the Assistant view (and/or can be saved as a Note) with clear headings, bullet points, and actionable recommendations
- [x] Unit and headless UI tests verify metric serialization into plain-language prompt context, missing-model fallback, and UI rendering

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

StudyFrog's Reports screen provides rich quantitative analytics (forecasting, FSRS stability/difficulty distributions, familiarity, leeches, calibration, and exam readiness), which can feel technical or overwhelming to interpret. Users should be able to ask the Assistant for a **layman-interpretable analysis report**—either via a built-in prompt/action in the Assistant or a one-click "Explain in plain language" trigger—that turns their real study metrics into clear, actionable advice.

### Design Notes

- Strictly local-first (Invariant P8): all report aggregation happens locally before prompt construction.
- Reuse `studyfrog-service::prompts` and existing `Assistant` prompt-run pipeline rather than creating a parallel model runner.
- Keep `.rs` files $\le 250$ LOC (Invariant P6) and zero inherent `impl` blocks (Invariant P1).

### Dependencies

- Existing Assistant prompt runner & `studyfrog-report` analytics (`studyfrog-service/src/prompts.rs`, `studyfrog-report`)

### Open Questions

- Should the "Explain in plain language" button also appear directly on the Reports header (navigating to Assistant and pre-filling/running the grounded prompt)?
- Should there be a deterministic offline fallback summary (pure Rust template) when no AI model is configured?
- Answer (STORY-0254 implementation, default taken): the progress analysis lives in the Assistant's "My progress" tab only. A button on the Reports header is not added yet, so the open question stays open.
- Answer (default taken): with no model, the deterministic fallback is the grounded prompt to copy. No pure Rust template summary is written yet, so that question stays open.
- Open: "Save as Note" is not implemented (the criterion says "and/or", so the tab rendering alone meets it). The retention target is not quoted in the prompt.
