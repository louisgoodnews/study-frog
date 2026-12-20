# DEC-0109: Bundle no CJK font for now

- **Status:** accepted on the owner's delegation; the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agent AGT-266, on the owner's standing rule that research decides questions the owner lacks expertise for. Recorded by the coordinator.
- **Items affected:** STORY-0295 to STORY-0306 (Chinese, Japanese, Korean), DEC-0084, EPIC-091
- **Research:** `RESEARCH-cjk-fonts.md` (draft, in the research worktree).
- **ADR:** none.

## Decision

No CJK font is bundled. The four CJK stories stay open. The route is option 3 from DEC-0084 (load the system CJK font at run time, EPIC-091), which is not built yet. Until then, option 5 applies: CJK text is not drawn with a bundled font.

## Reasons

- The full CJK fonts are 9.6 to 17.8 MB each, about 50 MB together. That is too large for the binary budget.
- The 1.6 MB subset holds only the 1,154 characters in the drafts. A learner's own CJK cards would show empty boxes, so the subset is ruled out.
- Option 3 adds no bytes but needs a per-OS lookup that is not built.

## What would make this wrong

- Learners need offline CJK on machines with no CJK system font.
- EPIC-091 stalls for a long time.
- A wider subset under 2 MB with full learner coverage, or one pan-CJK font, measures well. Neither was measured.

## Owner-only checks

- Binary size and start-up against the TASK-0386 budget.
- For option 3: whether a clean Windows, macOS and Linux install finds a CJK font and draws the drafted and learner-typed strings.
- Subset size for a wider learner set, and size of one pan-CJK font subset.
