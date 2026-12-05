# DEC-0029: Clear the line-limit regressions before the burn-down

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the owner, recorded by the coordinator
- **Research:** AGT-004 and the baseline research report (summarised in DEC-0028)
- **Items affected:** GAP-009, GAP-010, DEC-0028, DEC-0022
- **ADR:** none

## Question

DEC-0028 sets out four ways to pay down the line-limit baseline. The owner has not chosen between them.
The source check (`scripts/source/check_source.py`) fails on the current tree, so the gate cannot pass
until the regressions are cleared.

## Decision

Clear these now, without changing the limit or any ceiling upward:

1. The files that grew past their ceiling in `scripts/source/baseline.txt`, and the files the formatter
   pushed over theirs.
2. The stale baseline entries for files now at or under 150 lines.
3. The file over the limit with no entry (`crates/studyfrog-ui/src/pdf_ui/ink/apply.rs`).
4. The top-level items with no `///` comment or `docs/src/` page that the check reports.

Everything else in DEC-0028 stays open: the choice between keeping 150 with a burn-down and raising the
limit to 250, the milestone targets, whether ceilings tighten automatically, and the per-crate order.

## Consequences

- Ceilings only go down. No entry is raised to make a check pass.
- Splits of over-limit files create new files that are each at most 150 lines.
- The gate is verified in GitHub Actions (`ci.yml`, manual run on the branch), because the local
  machine has no Linux.
