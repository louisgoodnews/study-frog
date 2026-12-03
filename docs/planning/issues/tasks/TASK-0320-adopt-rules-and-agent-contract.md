---
id: TASK-0320
type: task
title: "Adopt the template rules and agent contract"
status: done
resolution: completed
priority: high
epic: EPIC-085
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a49c2a32]
pull_requests: []
labels: [tooling, docs]
created: 2026-12-03
updated: 2026-12-03
---

# TASK-0320: Adopt the template rules and agent contract

## Description

Bring in `WELCOME.md`, `docs/rules/`, `docs/agents/`, the forum and worktree scripts and the coordinator prompts. Fold `docs/rules/studyfrog.md` and `docs/contributing/` into the rules, and point `CLAUDE.md` at `WELCOME.md`.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated (the template's agent-script tests run in the gate)
- [ ] `scripts/check.sh` passes: the steps that run on Windows pass; clippy and tests need Linux and run in CI
- [x] Docs updated if behaviour changed

## Resolution

`WELCOME.md`, `CONTRIBUTING.md`, `docs/rules/`, `docs/agents/`, `docs/templates/`, `scripts/agents/` and the
coordinator prompts come from the template. StudyFrog's design principles, code style, testing notes and
commit conventions are folded into `docs/rules/studyfrog.md`; where they conflict with the template's
rules, the template's apply. `CLAUDE.md` points at `WELCOME.md`. Benchmarking and releasing moved to
`docs/guides/`, the architecture overview to `docs/architecture/README.md`. Decision records DEC-0001 to
DEC-0020 got the template's header; their sections are unchanged.

## Notes

- The app's prompt texts lived in `docs/prompts/`, which the template reserves for agent prompts. They moved
  to `assets/prompts/`; `crates/studyfrog-service/src/prompts.rs` includes them from there.
- No inherent `impl` stays a StudyFrog rule. It is stricter than principle 4, not in conflict with it.
- Accepted ADRs (0014, 0015) and release notes keep their old paths: they are not edited after the fact.

