---
id: BUG-0042
type: bug
title: "A script run by hand from the job editor is reported under the name of the job that uses that file"
status: fixed
resolution: fixed
severity: major
priority: medium
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [2a0d1809]
pull_requests: []
labels: [m12, console]
estimate: 1
created: 2026-11-22
updated: 2026-11-23
---

# BUG-0042: A script run by hand from the job editor is reported under the name of the job that uses that file

## Observed behaviour

Found while auditing STORY-0151 in the running app (2026-11-22). The job editor's "Run a script by hand" with `hello.py` and the arguments "xray yankee" logged "› script run hello.py xray yankee", then "started daily-hello; its output follows when it ends" and "+ script daily-hello finished". The job `daily-hello` uses `hello.py`, so the run was reported under the job's name, although the job's own schedule did not start it. The output and arguments are right.

Screenshot: `/tmp/claude-0/audit/g5/0151-console-run.png`.

Report a by-hand run under the file's name (or the job's name only when the run was started by that job). Check the Console and the exported log.

## Expected behaviour

- [x] Running a file by hand reports the file's name, e.g. 'hello.py', in the started and finished lines
- [x] A job's own runs still report the job's name

## Steps to reproduce

Not recorded separately before the move to `docs/planning/`.

## Environment

Not recorded separately before the move to `docs/planning/`.

## Root cause

Not recorded separately before the move to `docs/planning/`. See Notes.

## Resolution

### Fix

- Cause: `find_job` matches a job by its script file as well as its name, and the by-hand run took the job's name as its report name.
- Fix: `studyfrog-ui::script_runner::resolve_run` reports a run under the name typed unless that is the job's own name. The run keeps the job's access and timeout, so the by-hand run gains no access. A script of its own still runs with write access under its file name.
- Tests: `crates/studyfrog-ui/tests/script_run_name.rs` (four tests: by-hand file name with the job's policy, a job's own name, a script of its own, an unknown name).
- App evidence: the job editor's "Run a script by hand" (hello.py, arguments `xray yankee`) logged `started hello.py; its output follows when it ends` and `+ script hello.py finished`, with the log entry `script hello.py finished`; `script run daily-hello` still reports `daily-hello`.

## Notes

### Design Notes

- Touchpoints: `crates/studyfrog-ui/src/console_ui.rs`, `crates/studyfrog-service/src/scripting/script_launch.rs`.
- Guardrails: P6 (≤ 250 lines per file).

### Dependencies

- STORY-0151

### Open Questions

- None.
