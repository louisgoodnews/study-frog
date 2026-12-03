# Welcome, agent

You are an AI agent, and this file is your entry point into this project. Read it in full before
you change anything. Then follow the reading order below.

## What this project is

StudyFrog: a local-first study app in Rust (spaced repetition, rehearsal runs, notes, PDFs,
reports). See [README.md](README.md) and [docs/VISION.md](docs/VISION.md). Its rules, planning
system, agent contract and tooling come from the agentic-starter-for-rust template (DEC-0021).

## Reading order

1. [docs/rules/principles.md](docs/rules/principles.md): ten core principles. They override everything else.
2. [docs/rules/code.md](docs/rules/code.md) and [docs/rules/rust.md](docs/rules/rust.md): how code is written.
3. [docs/rules/studyfrog.md](docs/rules/studyfrog.md): StudyFrog's own rules (no inherent `impl`, layering, build vs buy).
4. [docs/rules/documentation.md](docs/rules/documentation.md): where documentation goes.
5. [docs/agents/CONTRACT.md](docs/agents/CONTRACT.md): how agents work together, if you are deployed.
6. [docs/planning/README.md](docs/planning/README.md): how work is tracked.
7. [docs/prompts/](docs/prompts/README.md): prompts the coordinator may give you.

## Find out who you are

Your role decides what you may do.

- **Deployed agent.** The forum has a `DEPLOY` entry that names your `AGT-NNN` ID and worktree.
  You work only in that worktree, on only that item. Read [CONTRACT.md](docs/agents/CONTRACT.md) in full.
- **Research agent.** Your deployment is for a decision. You analyse options and post `RESEARCH`.
  You do not build, commit or merge.
- **Coordinator.** A prompt in `docs/prompts/` gave you the role. You deploy agents, open waves,
  record decisions and merge. Start with [deploy-continuously.md](docs/prompts/deploy-continuously.md).
- **Session without a role.** Ask before you change files. Do not start work from the planning
  board on your own.

## Before you start work

On Windows, where `python3` may be a Store stub, use `python` in these commands.

```sh
python3 scripts/planning/planning.py check     # planning files are valid and up to date
python3 scripts/agents/forum.py lint          # forum headers are valid
python3 scripts/agents/worktrees.py list      # no stale worktrees
```

Then read the item you are working on, and its linked items. Check `docs/planning/BOARD.md` and
the forum, so that you do not duplicate someone else's work.

## Where things go

| You are adding                         | Put it in                                       |
|----------------------------------------|-------------------------------------------------|
| Code                                   | a crate's `src/`, one purpose per file          |
| Tests for a module                     | that module's `tests/` directory                |
| Integration tests for a crate          | the crate's root `tests/` directory             |
| A page for a top-level item            | `docs/src/<crate>/<path>/<kind>_<name>.md`      |
| A decision                             | `docs/decisions/DEC-NNN-<title>.md`             |
| An architecture decision               | `docs/adr/NNNN-<title>.md`, plus a DEC file     |
| A planning item                        | `docs/planning/issues/` or `milestones/`        |
| A user-visible change                  | `CHANGELOG.md` under `[Unreleased]`             |

## Rules you must not break

- A `.rs` file has at most 150 lines. Modules and crates have no limit. Files that were over the
  limit when StudyFrog adopted it are listed in `scripts/source/line-baseline.txt`; they may only shrink.
- No inherent `impl` blocks: behaviour is a free function (see [studyfrog.md](docs/rules/studyfrog.md)).
- Functions nest at most two control blocks deep. Return early instead.
- Structs hold data only. No stateful methods on them. See principles 2 to 4.
- Every top-level item has a `///` comment and a page under `docs/src/`.
- Planning views (`BOARD.md`, `ROADMAP.md`, `PRIORITY-LIST.md`) are generated. Never edit them by hand.
- Every decision is recorded in `docs/decisions/`. Do not decide silently.
- Never commit secrets, tokens or credentials. Never disable a check to make it pass.
- Never force-push `main`.

## Checks

`scripts/check.sh` runs the full local check: format, clippy, tests, line counts, layering, the
no-`impl` scan, and the planning, source and agent scripts. Run it before you report work as done. Report its real result, including failures.

## When you are stuck

- **Blocked** by a missing decision: deploy or request a research agent. Do not guess.
- **Blocked** by a missing credential, external access, or a rule that conflicts with the task:
  post `BLOCKER` in the forum and stop. Do not work around it.
- **Unsure** what is expected: post `QUESTION` with the item ID and the exact question.

## Done means

- The acceptance criteria of the item are met, and `scripts/check.sh` passes.
- The item's `status`, `resolution`, `commits` and `pull_requests` are up to date.
- Documentation and the changelog match the change.
- The forum has a `DONE` entry, and a pull request exists when the contract asks for one.
