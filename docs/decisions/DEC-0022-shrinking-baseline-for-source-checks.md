# DEC-0022: A shrinking baseline for the source checks

- **Status:** accepted
- **Date:** 2026-12-03
- **Decided by:** owner (DEC-0021: the template's rules win), applied by the session that merged it
- **Research:** counts from `scripts/source/check_source.py` on commit a49c2a32
- **Items affected:** TASK-0321, GAP-009, GAP-010
- **ADR:** none

## Question

The template's source checks fail on existing code: 718 `.rs` files are over 150 lines, and 2,534
top-level items have no `///` comment and no `docs/src/` page. How does StudyFrog adopt the checks
without disabling them?

## Options

1. **Fix everything first.** Split 718 files and write 2,534 comments before the check runs. Cost:
   weeks of work, with the gate off in the meantime.
2. **Shrinking baseline.** List each existing problem in `scripts/source/baseline.txt`. A listed file
   may not grow, a listed item may stay undocumented, and an entry that no longer matches a problem
   fails the check, so the list can only shrink. New code meets the rules in full from the start.
3. **Keep 250 lines and skip the pages.** Cost: contradicts DEC-0021.

## Decision

Option 2. The checks run in `scripts/check.sh` from now on, at the template's limits.

## Rationale

The gate stays on for everything new, the old debt is visible as a list with a count, and the
stale-entry rule stops the list from growing back.

## Consequences

- `scripts/source/baseline.py` applies the list; `scripts/source/pages.py` wrote 5,972 pages for
  items that already had a `///` comment.
- `scripts/linecount.sh` (250 lines) is removed; `check_source.py` enforces 150.
- GAP-009 tracks the oversized files and GAP-010 the undocumented items.
