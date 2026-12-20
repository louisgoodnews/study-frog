# DEC-0087: Deployed agents implement and merge first; one build at the end, then a fix agent

- **Status:** accepted (2026-12-20: the owner chose this in answer to the build-gate question)
- **Date:** 2026-12-20
- **Decided by:** the owner (chat, answer to "How should deployed agents verify their work?": deploy agents on code,
  merge as soon as an agent is done with the implementation, then run one build once all issues are implemented, and
  run a fix agent if it fails)
- **Items affected:** STORY-0329, TASK-0373, STORY-0326, STORY-0327, and the gap-009 and gap-010 branches waiting in
  `worktrees/`
- **ADR:** none

## Question

`docs/agents/CONTRACT.md` builds in waves, and each build runs `scripts/check.sh` before a merge (sections 6 and 8).
The owner's standing rule is not to run `scripts/check.sh`, because it overloads the machine. How do deployed agents
verify their work?

## Decision

- **Implement now, build later.** Agents change code and docs in their worktrees. They do not build, test or run
  `scripts/check.sh` while implementing. Editing is not a build (CONTRACT section 6).
- **Merge per item.** When an agent has finished the implementation, its branch is merged into `main` without waiting
  for a build. This departs from CONTRACT section 8, which requires a passing check before the PR.
- **One build at the end.** When all deployed items are implemented, the coordinator opens one wave and runs the build
  once, with `scripts/check.sh`, in the shared build directory from DEC-0061.
- **Fix agent on failure.** If that build fails, the coordinator deploys an agent to debug and fix the failing items, in
  one new wave, and repeats until it passes.
- **Cleanup between builds.** The shared build directory is cleaned before the build wave (`cargo clean`), as the
  standing rule requires, so the disk does not fill.

## Consequences

- `main` may hold unbuilt code between the merges and the final build. It is not expected to pass until the final build
  passes.
- This decision is an exception for this deployment. The contract still applies to later deployments unless the owner
  changes it, through a pull request under CONTRACT section 11.
- The gap-009 and gap-010 worktrees posted `READY` without a wave. They are merged under this decision only when the
  coordinator reviews them.
