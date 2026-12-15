# DEC-0062: Epic and bug branches, task and story worktrees, and the build directory in the cloud container

- **Status:** accepted
- **Date:** 2026-12-14
- **Decided by:** COORD, under the owner's request to manage Haiku agents, "each on their own branch and worktrees
  according to per epic/bug issue branch and per task/story/other issue worktrees"
- **Research:** none; the branch model is the owner's request, the build directory follows DEC-0061
- **Items affected:** every item deployed in the run that starts on 2026-12-14
- **ADR:** none (DEC-0061 and ADR 0020 already set the shared build and the waves; this record adapts them)

## Question

How are branches and worktrees laid out for this run, and which build directory do the agents share, now that the
run happens in a Linux cloud container rather than on the owner's machine that DEC-0061 names?

## Options

1. **One branch and one worktree per item, all from `main`** (CONTRACT.md section 5 as written). Simple; an epic's
   stories and tasks reach `main` one by one, so a half-finished epic is spread over `main`.
2. **One integration branch per epic or bug, one worktree per task, story or other item.** An epic's items merge into
   the epic's branch first, and the epic branch reaches `main` through one pull request. This is the owner's request.

## Decision

Option 2, as the owner asked, with the build directory and the waves of DEC-0061 adapted to this container:

- **Epic.** Branch `epic/<epic-id>-<slug>`, created from `main`. It holds no worktree of an agent; the coordinator
  merges its items into it and opens one pull request from it into `main`.
- **Bug.** Branch `bug/<bug-id>-<slug>`, created from `main`. A bug has no children, so its agent works in the
  worktree `worktrees/<bug-id>-<slug>` on that branch.
- **Task, story, gap or other item.** Worktree `worktrees/<id>-<slug>` on branch `<type>/<id>-<slug>`. The branch is
  created from its parent epic's branch when the parent epic is open, and from `main` otherwise (no parent, or a
  parent epic that is closed). It merges into the branch it was created from.
- **Build directory.** `CARGO_TARGET_DIR=/home/user/study-frog/target` (the main checkout's `target/`), with
  `CARGO_PROFILE_TEST_DEBUG=0`. Each integration test binary of `studyfrog-ui` carries about 370 MB of debug
  information, and the container's disk filled three times on 2026-12-14 without the setting. Both are set in each
  agent's environment, never in `.cargo/config.toml`.
- **Waves.** As DEC-0061: an agent builds only inside a wave the coordinator opens, one at a time. Between waves the
  coordinator deletes test executables over 50 MB from `target/debug/deps` when free space is under 30 GB.
- **Agent IDs.** This run starts at `AGT-101`. The forums of earlier runs were local to the owner's machine and are
  not in this checkout, so the IDs they used cannot be read here; starting at 101 avoids reusing one.

## Rationale

The owner asked for this layout. It also keeps an epic's partial work off `main` until the epic's branch is reviewed
as a whole. The path in DEC-0061 exists only on the owner's machine; the container has one checkout, at
`/home/user/study-frog`, and a disk that cannot hold the debug information of every test binary.

## Consequences

- CONTRACT.md section 5 (worktrees from `origin/main`) and section 8 (one pull request per item into `main`) apply to
  items without an open parent epic. Items under an open epic merge into the epic's branch instead, and the epic's
  pull request is the one into `main`.
- Test binaries built in this run have no debug information, so a test failure prints no source line numbers in a
  backtrace. Re-run a single failing test with the default profile to see them.
- DEC-0061 still governs runs on the owner's machine.
