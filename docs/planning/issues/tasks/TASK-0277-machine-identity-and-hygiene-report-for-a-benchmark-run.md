---
id: TASK-0277
type: task
title: "Machine identity and hygiene report for a benchmark run"
status: done
resolution: completed
priority: medium
story: STORY-0201
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m14, perf, tooling]
estimate: 1
created: 2026-11-22
updated: 2026-11-22
---

# TASK-0277: Machine identity and hygiene report for a benchmark run

## Description

Part of STORY-0201. A result is comparable only with the machine and state it came from.

`scripts/bench-machine.sh <label>` is read-only. It reads sysfs and /proc, and the cpufreq and boost settings
are reported as found; the owner sets them with root before a run.

## Definition of done

- [x] scripts/bench-machine.sh prints the identity and hygiene fields as key=value lines
- [x] It warns for each hygiene item not met, and records neither hostname nor user name

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

- Checked here: the script ran in this container and printed every field. It warned for governor, boost and
  uncommitted files, as it should. The container has no cpufreq controls, so the warnings are expected here.
- Intel pstate `no_turbo` is read when present; otherwise the generic cpufreq `boost` flag.

### Dependencies

STORY-0201.
