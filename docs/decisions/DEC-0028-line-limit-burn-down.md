# DEC-0028: How to burn down the line-limit baseline

- **Status:** accepted (option C, per-crate plan, 2026-12-06)
- **Date:** 2026-12-05
- **Decided by:** the owner, recorded by the coordinator
- **Research:** counts from `git ls-files '*.rs'` and `scripts/source/check_source.py` on commit 0cfa597e; options from the research report summarized in this file
- **Items affected:** GAP-009, TASK-0321, DEC-0021, DEC-0022
- **ADR:** none (no change to the crate layout)

## Question

The rule is at most 150 lines per `.rs` file (DEC-0021, `docs/rules/principles.md`). DEC-0022 adopted
`scripts/source/baseline.txt`, which grandfathers over-limit files and may only shrink. The baseline no
longer matches the tree:

- 699 tracked `.rs` files are over 150 lines (GAP-009, 2026-12-05). The largest is 272 lines,
  `crates/studyfrog-ui/src/library_bulk.rs`.
- `baseline.txt` has 713 `lines` entries. 15 of them are stale: the file is now at or under 150 lines,
  so the check fails until the entries are removed.
- `crates/studyfrog-ui/src/pdf_ui/ink/apply.rs` (155 lines) is over the limit and has no entry.
- 16 files have grown past their recorded ceiling in `baseline.txt`. Examples: `studyfrog-ui/src/library_bulk.rs`
  (272 lines, ceiling 250) and `studyfrog-ui/src/setup/games.rs` (242, ceiling 216). Together the over-limit
  files hold 34,127 lines above 150.

The source check therefore fails on the current tree. The owner has to decide how the debt is paid down,
and at what limit.

## Options

- **A. Keep the ratchet; fix regressions first, then burn down opportunistically.**
  Remove stale entries and split grown or new over-limit files first, so the check passes. After that, a
  file is split when someone touches it.
  - Cost: low and immediate. The gate passes again.
  - Trade-off: no target date. The 699 files may stay over the limit for a long time. Nothing forces
    progress except edits to a file.

- **B. Time-boxed burn-down with milestone targets.**
  Set two milestones: every file at most 200 lines, then every file at most 150 lines. Each milestone has a
  date and a count, tracked in the planning system.
  - Cost: a planning item per milestone and a count to report. Splitting effort is front-loaded.
  - Trade-off: the targets are only as good as the dates. A missed target needs a decision (extend, or
    accept the miss in a new DEC). A 200-line step is a second threshold that the rules do not name.

- **C. Per-crate plan.** Work one crate at a time, starting with the smallest crates and ending with
  `studyfrog-ui` (364 files, 53% of the excess lines).
  - Cost: needs a per-crate table of files and excess lines, and an owner for each crate's pass.
  - Trade-off: the easy crates clear quickly and show progress. `studyfrog-ui` is the bulk of the work and
    will come last, so most of the debt stays visible for a long time.

- **D. Raise the limit to 250 lines.**
  - Cost: needs a superseding DEC. It contradicts DEC-0021 (the template's rules win) and
    `docs/rules/principles.md`, and it would make most of the 699 files compliant without any split.
  - Trade-off: the check becomes quieter, but the single-purpose goal of principle 9 is weakened. The
    template's standard is given up, not met.

## Research recommendation

The research recommended A now, then C with the B targets, and keeping 150. This is a recommendation, not a
decision. The owner chooses.

## Owner questions

1. **Limit:** keep 150 (as the rules say), or raise to 250 (option D, which needs a superseding DEC)?
2. **Path:** A alone, C with B's targets, or another combination?
3. **Milestones (if B or C):** are the 200-line and 150-line targets right? What dates, and which crate
   goes first after the smallest ones?
4. **Ceilings on shrink (tooling change):** when a file shrinks, should its `baseline.txt` ceiling tighten
   automatically to the new count, so it cannot grow back to the old value? This means changing
   `scripts/source/baseline.py`, which is not part of this DEC.
5. **Order of work:** fix the files that grew past their ceiling and the unlisted file (`apply.rs`) first,
   or later? Fix the 15 stale entries in the same change, or in a separate one?
6. **Undocumented items:** the 22 undocumented items (GAP-010 territory) are fixed first, or later, or
   with the splits they sit in?
7. **Commits:** each split in its own commit, or one commit per crate? Each commit must pass
   `scripts/check.sh`.

## Decision

<!-- To be filled in by the owner. Until then this DEC stays proposed and the baseline stays as it is. -->

## Rationale

To be written with the decision.

## Consequences

To be written with the decision. Whatever is chosen, the baseline only shrinks, and the stale-entry rule
in `check_source.py` stays on.

## Not yet confirmed

- The counts of 699 over-limit files, 16 grown files, 15 stale entries and 1 unlisted file were checked
  against the baseline on this commit with a line count, not with the full `check_source.py` run (which is
  slow on this machine). The `doc` and `page` entries (2,524 and 2,523) were not re-counted.
- The count of 22 undocumented items is taken from the research brief; GAP-010 holds the list.
- The 53% share of excess lines for `studyfrog-ui` is taken from the research brief.

## Decision (2026-12-06)

The owner chose **option C**: a per-crate burn-down. The limit stays at 150 lines (DEC-0021). Each crate is worked on in
turn, smallest first, and `studyfrog-ui` last. A file is split into modules of at most 150 lines with no behaviour change.
Ceilings in `scripts/source/baseline.txt` only shrink. The 200-line and date targets of option B were not chosen, so no
milestone dates are set here; the per-crate counts are tracked in GAP-009.

