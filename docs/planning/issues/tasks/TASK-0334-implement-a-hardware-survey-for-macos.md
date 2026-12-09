---
id: TASK-0334
type: task
title: "Implement a hardware survey for macOS"
status: done
resolution: completed
priority: high
story: STORY-0206
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0068, STORY-0206]
duplicate_of: null
references: [crates/studyfrog-service/src/ollama/audit_probe.rs, crates/studyfrog-service/src/ollama/audit_parse.rs, crates/studyfrog-service/src/ollama/fit.rs]
commits: [f474c35e]
pull_requests: []
labels: [macos, agent, ollama, hardware]
created: 2026-12-04
updated: 2026-12-09
---

# TASK-0334: Implement a hardware survey for macOS

## Description

The hardware audit for local Ollama models (STORY-0206) has a macOS branch, `mac_hardware` in
`crates/studyfrog-service/src/ollama/audit_probe.rs`. It reads the CPU flags, the core count, the total memory
(`hw.memsize`), the free memory (`vm_stat`), and marks an Apple Silicon Mac as one shared GPU with no memory
figures. That is incomplete:

- The GPU is reported as a generic "Apple GPU". Its model and its core count are not read.
- Intel Macs report no GPU at all, so a discrete AMD GPU in an Intel Mac is invisible.
- On Apple Silicon the memory is unified. The survey should say so, so that the fit rule treats the whole memory
  as shared, not as video memory with a separate figure.
- A failed probe (`sysctl`, `vm_stat`, `system_profiler`) leaves its value unknown without saying which probe failed.

Build the macOS survey so that every figure the fit rule needs is read, and each missing one names its probe.
Use the existing `run_timeout` probe and the parsers in `audit_parse.rs`. The GPU and memory figures come from
`system_profiler SPDisplaysDataType -json` and `sysctl`.

## Definition of done

- [x] Apple Silicon and Intel Macs each report their GPU model, and the unified memory of Apple Silicon is marked shared
- [x] Each probe that fails is named in the audit, instead of leaving a silent unknown
- [x] Parsers are tested with recorded command output from both Mac kinds; no test needs a Mac
- [x] The fit rule (`fit.rs`) gives a fit for the Macs covered by the recorded outputs
- [x] `scripts/check.ps1` or `scripts/check.sh` passes
- [x] Docs updated, and the CHANGELOG names this item

## Resolution

Implemented `audit_macos` and `audit_mac_parse` in `studyfrog-service` (`system_profiler SPDisplaysDataType -json`, `sysctl`, and `vm_stat`), reporting Apple Silicon GPU models/core counts with `shared: true` unified memory and Intel Mac discrete/integrated GPUs, naming failed probes in `Audit::notes`, and verified with recorded Mac outputs in `ollama_audit_macos.rs`.

## Notes

Windows and Linux are covered by BUG-0068 (Windows) and the Linux probes already in `audit_probe.rs`. This task
is macOS only, so that the probes can be reviewed on a Mac that the project owner can test.
