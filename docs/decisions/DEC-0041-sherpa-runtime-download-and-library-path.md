# DEC-0041: The sherpa-onnx runtime is one archive unpacked into `speech/sherpa-onnx`; the library path is set per platform

- **Status:** accepted
- **Date:** 2026-12-06
- **Decided by:** the implementer of STORY-0325, under ADR 0016, DEC-0030, DEC-0037 and DEC-0038
- **Research:** the implementation of STORY-0325 (`crates/studyfrog-net/src/speech_runtime_plan.rs`, `runtime_unpack.rs`,
  `speech_fetch.rs`; `crates/studyfrog-speech/src/runtime_layout.rs`, `lib_path.rs`, `runtime_failure.rs`)
- **Items affected:** STORY-0325, STORY-0322, STORY-0324, DEC-0030, DEC-0037, DEC-0038, DEC-0040
- **ADR:** none (ADR 0016 already sets the child-process route)

## Decision

1. **The download.** The runtime is one file in the setup wizard's speech section, offered on Windows only:
   `sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2` from the sherpa-onnx v2.0.3 release. Size 27 162 680 bytes and
   SHA-256 `dd1eea0b1f88733aefebd8397412b7f17d00fa1d44140f4c69d11f060c0156d5` are the release asset record (GitHub's
   release API for tag `v2.0.3`: `size` and `digest`). The archive was not downloaded to check them. The Linux runtime
   archive is not chosen here and is not offered.
2. **Placement.** The archive is staged as `.part` and renamed only after its digest matches (DEC-0037), then unpacked
   into `speech/sherpa-onnx` under the models folder (DEC-0038). The archive's top folder is dropped, so the program
   sits at `speech/sherpa-onnx/bin/sherpa-onnx-offline.exe` and the libraries at `speech/sherpa-onnx/lib`.
   DEC-0040 item 4 names `<app home>/speech/sherpa-onnx` for the same runtime; this decision places it under the models
   folder instead, as the story asks. The coordinator reconciles the two when accepting this decision.
3. **Layout source.** The `bin` and `lib` folders come from the sherpa-onnx v2.0.3 Windows workflow
   (`.github/workflows/windows-x64.yaml`): the archive holds `bin/` (programs and DLLs) and `lib/` (DLLs and import
   libraries), with one top folder named after the archive. The Linux layout is taken from the same project's CMake
   output directories (`bin` for programs, `lib` for libraries) and is not yet checked against a Linux archive.
4. **Library path.** The adapters set the platform's library variable for the child process, prepending the program's
   folder and the `lib` folder to the current value: `PATH` on Windows, `LD_LIBRARY_PATH` on Linux. The current value is
   kept after them. The path is a pure function (`studyfrog_speech::lib_path`) so both platforms are tested on either host.
5. **Failure reasons.** A run that fails says why: a missing program names its path; a missing DLL (Windows error 126) is
   named as a DLL; a non-zero exit gives the exit code and the first line of error output. No reason is empty.
6. **Extraction.** The archive is unpacked with the `bzip2` and `tar` crates (P10: decompression and tar parsing are
   general problems, so they are bought). Entries with `..`, absolute paths or links are refused.

7. **Owner's choice of library path (2026-12-08): option A.** The owner chose to keep item 4 as written: the child
   process gets `PATH` (Windows) and `LD_LIBRARY_PATH` (Linux) with the program's folder and `lib` prepended. Options
   considered: B, copying the DLLs next to the program; C, registering the DLL folder in-process (`AddDllDirectory`).
   Neither was built.

## Consequences

- Speech-to-text and read-aloud find the runtime at one path on Windows; the app does not yet build the paths (STORY-0322
  and STORY-0324 left that open).
- Placement follows DEC-0038 (the models folder), not the app home named in DEC-0040 item 4.
- The extracted size is not known. `ATTRIBUTIONS.md` keeps "extracted size unknown" until the archive is measured.
- The Windows end-to-end check (a transcription through the real runtime) is by hand on the reference machine and is
  not done.
