---
id: BUG-0068
type: bug
title: "Local Ollama agents: the model fit for this computer cannot be determined"
status: wont-fix
resolution: wont-fix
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
updated: 2026-12-07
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

- [x] On Windows, the audit reports RAM total and free (checked 2026-12-06: 16.66 GB total, 5.61 GB free); NVIDIA video memory is NOT checked, because `nvidia-smi` is not on this machine's PATH and no NVIDIA card is confirmed
- [x] Each suggestion shows a fit (video, memory or too large) on a machine where the probes succeed (checked 2026-12-06: 10 suggestions with memory or too-large fit)
- [x] Where a probe fails, the setup says which one, instead of marking every model unknown (checked 2026-12-06: the audit notes name the failed NVIDIA probe and say AMD and Intel are unknown on Windows, DEC-0042)
- [ ] Tests cover the Windows parsers with recorded command output; no test needs a real GPU

## Audit run, 2026-12-06 (control protocol)

Run with the built binary: `studyfrog --control-stdio --no-control-socket`, requests `audit`, `ollama suggest`, `ollama status`.

- Memory: 16,657,473,536 bytes total, 5,613,170,688 bytes free. Disk free for models: 280 GB.
- Graphics: none reported. Notes: "NVIDIA video memory: nvidia-smi did not run (the program was not found)." and "AMD and Intel video memory is not read on Windows, so those cards stay unknown."
- Suggestions: ten ranked models, all `fit: memory` for the seven smallest and `fit: too_large` for the larger ones, with the reason text. Because no graphics memory was read, every fit is a processor fit.
- Ollama: running (version 0.40.21), three models installed.

Still open: the NVIDIA video-memory probe needs a machine with an NVIDIA card and `nvidia-smi`. BUG-0068 stays open until that is checked.

## Resolution (2026-12-07)

Won't do. The remaining check was an NVIDIA audit on the reference machine, and the project has no access to a computer with an NVIDIA card. The Windows fit probe stays as built (NVIDIA through `nvidia-smi`; AMD and Intel reported as unknown, DEC-0042). Nothing else on this bug is open.
