---
id: BUG-0068
type: bug
title: "Local Ollama agents: the model fit for this computer cannot be determined"
status: in-progress
resolution: null
severity: major
priority: high
story: STORY-0206
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0206, GAP-012]
duplicate_of: null
references: [crates/studyfrog-service/src/ollama/audit_probe.rs, crates/studyfrog-service/src/ollama/fit.rs, crates/studyfrog-service/data/ollama_catalog.toml]
commits: []
pull_requests: []
labels: [windows, agent, ollama, hardware]
created: 2026-12-04
updated: 2026-12-06
---

# BUG-0068: Local Ollama agents: the model fit for this computer cannot be determined

## Observed behaviour

When setting up a local agent through Ollama, the assistant cannot say which models fit this computer.
Every suggestion is marked as fit unknown, so no model is recommended as running here.

## Expected behaviour

The hardware audit reads the free memory and the graphics card, and each suggestion is marked as running in
video memory, in memory, or too large.

## Root cause (read from the code, not yet run on Windows)

- `read_audit` in `crates/studyfrog-service/src/ollama/audit_probe.rs` returns no RAM figures and no GPUs for
  `Os::Windows | Os::Other`. Its branch is `(CpuInfo::default(), None, None, Vec::new())`.
- `fit_of` in `fit.rs` returns `Fit::Unknown` when the RAM figure is missing and no video memory is known, so
  every model in the catalog is unknown on Windows.
- The probe for `nvidia-smi` runs only in the Linux branch, so a Windows machine with an NVIDIA card also
  reports no video memory.
- The Windows support was left as a known gap: the audit's own doc comment says it "reads no values there yet".

## Steps to reproduce

1. On Windows, open the Ollama setup assistant (STORY-0206) or the agent setup.
2. Run the hardware audit.
3. Observe that the fit of every suggested model is unknown.

## Fix options

1. Windows RAM: `Get-CimInstance Win32_OperatingSystem` (`TotalVisibleMemorySize`, `FreePhysicalMemory`), run
   through the existing `run_timeout` probe, parsed like the Linux and macOS figures.
2. Windows GPU: run `nvidia-smi` on Windows too (it ships with the NVIDIA driver). AMD and Intel on Windows
   need a probe of their own, or stay unknown and say so. Owner decision (DEC-0042, as reported by the coordinator):
   AMD and Intel stay unknown on Windows and the setup screen says so; no probe is built for them.
3. Show the unknown cause in the UI, so the user knows which probe failed rather than seeing a silent "unknown".

## Acceptance criteria

- [ ] On Windows, the audit reports RAM total and free, and any NVIDIA card's video memory
- [ ] Each suggestion shows a fit (video, memory or too large) on a machine where the probes succeed
- [ ] Where a probe fails, the setup says which one, instead of marking every model unknown
- [ ] Tests cover the Windows parsers with recorded command output; no test needs a real GPU
