# StudyFrog: working rules

Read [WELCOME.md](WELCOME.md) first and follow its reading order. The rules are in `docs/rules/`
(principles first, then [studyfrog.md](docs/rules/studyfrog.md) for this project's own rules).
Hard constraints: files at most 150 lines (older files are on a shrinking baseline), nesting at most
two levels, no inherent `impl` blocks, single purpose, a `///` comment and a `docs/src/` page for
every top-level item, performance by measurement.

## Always, on every change
1. **Board:** set the work item's `status:` in `docs/planning/**` when work starts (`in-progress`),
   is blocked, or closes (`done`/`fixed` plus a `resolution`, `commits` and `updated`); then run
   `python scripts/planning/planning.py generate` and commit the generated views in the same commit.
   Never edit `docs/planning/BOARD.md`, `ROADMAP.md` or `PRIORITY-LIST.md` by hand.
2. **Changelog:** add a line under `## [Unreleased]` in `CHANGELOG.md` for every user- or
   developer-visible change (Added / Changed / Fixed / Removed), naming the item ID.
3. **Gate:** `scripts/check.sh` must pass before committing. Clippy and the tests need Linux.
4. **Commits:** Conventional Commits subject, imperative, with a `Refs: TASK-xxxx` footer
   ([git.md](docs/rules/git.md), [studyfrog.md](docs/rules/studyfrog.md#commits)).
5. **Status:** update `STATUS.md` (next item, open flags) when the active item changes.
6. **Priority list:** work follows the generated `docs/planning/PRIORITY-LIST.md`; report each item
   when it is done and verified.
7. **Decisions:** record every decision in `docs/decisions/` (DEC-NNNN); architectural ones also
   get an ADR in `docs/adr/`.

## Build vs buy (P10)
If you can build a better implementation than an external crate for our needs, build it. Keep crates
for hard general problems (SQLite, GUI, ML runtime, CommonMark). Note the comparison in the task.

## Where things are
Planning `docs/planning/`; rules `docs/rules/`; agent contract `docs/agents/`; agent prompts
`docs/prompts/`; decisions `docs/decisions/`; ADRs `docs/adr/`; specs `docs/specs/`; architecture
`docs/architecture/`; guides (benchmarking, releasing) `docs/guides/`; per-item source docs
`docs/src/`; the app's AI prompt texts `assets/prompts/`.
