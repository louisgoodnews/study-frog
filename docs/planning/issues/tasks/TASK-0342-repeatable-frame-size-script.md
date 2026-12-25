---
id: TASK-0342
type: task
title: "Add a repeatable frame-size script for the studyfrog_ui debug rlib"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: []
blocks: [TASK-0345]
relates_to: [EPIC-086, BUG-0064]
duplicate_of: null
references: [docs/research/state-size-options.md, docs/decisions/DEC-0050-box-the-largest-state-field-first.md, scripts/planning/planning.py]
commits: []
pull_requests: []
labels: [windows, ui, perf]
created: 2026-12-07
updated: 2026-12-24
---

# TASK-0342: Add a repeatable frame-size script for the studyfrog_ui debug rlib

Part of EPIC-086 (make State cheaper to pass by value) and BUG-0064. The research note
(`docs/research/state-size-options.md`) measured every frame with a scratch script that was not committed.
Each later step of EPIC-086 needs the same numbers, so the method must live in the repo.

## Method

Read the prologue of each function in `llvm-objdump -d -C` output of `libstudyfrog_ui.rlib` (debug build). The
frame is the immediate of `subq $N, %rsp`, or of `movl $N, %eax` followed by `subq %rax, %rsp` after `__chkstk`,
read from the first 30 instructions of the function. Objdump is the one shipped with the toolchain
(`llvm-tools`). Standard library only, like `planning.py`.

## Acceptance criteria

- [x] A script under `scripts/measure/` (name chosen by the implementer) takes the objdump text (or the rlib) and
      prints frame bytes, copy count and the demangled name, one line per function, largest first
- [x] A regex argument filters names (for example `studyfrog_ui::update::`), so the dispatch path can be printed alone
- [x] A unit test (`test_*.py`, next to the script) covers the two prologue forms and the `::h<hash>` suffix strip,
      using a small fixture of objdump lines in the `addr<TAB>bytes<TAB>mnemonic operands` format
- [x] Measurement: on the same Windows machine and toolchain (rustc 1.99.1), the script reports
      `hooks::around` 122,768, `update::step` 13,840 and `update::update` 13,800 bytes (the values in the research
      note), within 1 percent, on the debug rlib built from the same commit. If main has moved, rebuild the note's
      table, not the numbers
- [x] `python scripts/planning/planning.py check` and `python scripts/source/check_source.py` pass
- [x] The script is 150 lines or fewer, or it is split

## Notes

- Deferred by the owner on 2026-12-09 (DEC-0058): the script is committed (e9c766fb, 6cb5207d) and is used by
  TASK-0344 on Linux; the Windows measurement box waits until the owner picks this task up again.

The method is a stand-in for a stack measurement: it gives frame reservations, not stack depth (TASK-0343).

### Method, as built (2026-12-09)

- Script: `scripts/measure/frame_sizes.py` (CLI), `frame_forms.py` (prologue forms), `frame_parse.py`
  (objdump parsing, copy count, hash strip), `test_frame_parse.py` (fixtures). Standard library only; the
  unit tests run in `scripts/check.sh` through a new `unittest discover -s scripts/measure` line.
- Run: `python3 scripts/measure/frame_sizes.py --rlib <rlib> [--filter REGEX] [--top N] [--objdump PATH]`.
  The rlib is read with `llvm-objdump -d -r -C`. `--text FILE` reads a saved dump instead.
- Frame: the stack reservation read from the first 30 instructions. Forms: direct `subq $N, %rsp`;
  Windows `movl $N, %eax` + probe call + `subq %rax, %rsp`; `__rust_probestack` (same shape); inline
  `leaq -N(%rsp), %r11`; unrolled probe (`subq $0x1000` each followed by `movq $0x0, (%rsp)`, then the last
  `subq`, summed); loop (`movq %rsp, %r11`, `subq $N, %r11`, probe loop, then the `subq` after `jne`, summed).
  The probe target name is on a relocation line in an unlinked rlib, so the probe call is matched by mnemonic.
- Copy count (chosen in TASK-0342, the research note defines none): the number of relocations in the body that
  name `memcpy` or `memmove`. A debug build copies large by-value values with these calls. Direct calls show as
  `R_X86_64_PLT32` and address loads as `R_X86_64_GOTPCREL` on Linux; COFF names (`IMAGE_REL_*`) are accepted too.
  Without `-r` the copy count is always 0, because a call to an external symbol shows no name in `-d` output.
- Repeated symbols keep the largest frame (research note rule). Names are printed without the `::h<hash>` suffix.

### Linux measurement (NOT the Windows measurement)

- Commit: `35a0562c` (HEAD when built; the code tree was clean, only planning files and this task changed).
- Toolchain: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `llvm-objdump` LLVM 23.1.5 at `/usr/bin/llvm-objdump`.
- Build: `cargo build -p studyfrog-ui` (debug, `target/debug/deps/libstudyfrog_ui-2d76f5d11134ee94.rlib`).

The three named functions (Linux values; the Windows note gives 122,768, 13,840 and 13,800):

| function | Linux frame (bytes) | copies | Windows note (bytes) | difference |
|---|---:|---:|---:|---:|
| `studyfrog_ui::hooks::around` | 123,928 | 6 | 122,768 | +1,160 (+0.9%) |
| `studyfrog_ui::update::step` | 13,944 | 1 | 13,840 | +104 (+0.8%) |
| `studyfrog_ui::update::update` | 13,896 | 2 | 13,800 | +96 (+0.7%) |

The percentages are close, but they compare two different compilations (Linux and Windows) and are not the
TASK-0342 criterion. `studyfrog_ui::update::vault::tick` is 536 bytes on Linux against 146,528 on Windows: its
Linux body is different, and it was not examined further.

Top 20 overall (Linux):

| frame (bytes) | copies | name |
|---:|---:|---|
| 181,288 | 21 | `studyfrog_ui::planner::exam_sched::update_impl::update` |
| 161,848 | 12 | `studyfrog_ui::view::wizard::update::update` |
| 149,416 | 15 | `studyfrog_ui::run_update::update` |
| 140,344 | 17 | `studyfrog_ui::vault_ui::vault_opened` |
| 136,232 | 12 | `studyfrog_ui::editor::update` |
| 123,928 | 6 | `studyfrog_ui::hooks::around` |
| 122,904 | 49 | `studyfrog_ui::poll_ui::vault_polled` |
| 121,752 | 13 | `studyfrog_ui::agent_chat::send_chat_message` |
| 121,320 | 12 | `studyfrog_ui::run_update::choice::update` |
| 111,384 | 13 | `studyfrog_ui::setup::case::check::submit` |
| 108,808 | 14 | `studyfrog_ui::agent_run::send_wiki` |
| 108,248 | 12 | `studyfrog_ui::agent_run::chat` |
| 107,416 | 9 | `studyfrog_ui::setup::mock_exam::update` |
| 102,184 | 54 | `studyfrog_ui::editor::loaded::loaded` |
| 96,456 | 8 | `studyfrog_ui::vault_ui::started` |
| 95,560 | 12 | `studyfrog_ui::update::vault::open_group` |
| 95,208 | 8 | `studyfrog_ui::agent_types::progress::built` |
| 95,000 | 7 | `studyfrog_ui::update::families_f::tools_group` |
| 94,680 | 8 | `studyfrog_ui::agent_ui::update` |
| 94,472 | 7 | `studyfrog_ui::update::vault::settings_group` |

Filter `studyfrog_ui::update::` (Linux):

| frame (bytes) | copies | name |
|---:|---:|---|
| 95,560 | 12 | `studyfrog_ui::update::vault::open_group` |
| 95,000 | 7 | `studyfrog_ui::update::families_f::tools_group` |
| 94,472 | 7 | `studyfrog_ui::update::vault::settings_group` |
| 81,944 | 6 | `studyfrog_ui::update::families_c::people_group` |
| 81,928 | 6 | `studyfrog_ui::update::families_d::shell_group` |
| 81,768 | 6 | `studyfrog_ui::update::families_b::exam_learn_group` |
| 81,256 | 6 | `studyfrog_ui::update::families_a::setup_group` |
| 81,112 | 6 | `studyfrog_ui::update::families_e::study_group` |
| 68,776 | 5 | `studyfrog_ui::update::rehearsal::rehearsal_group` |
| 68,088 | 7 | `studyfrog_ui::update::vault::recent_group` |
| 54,184 | 4 | `studyfrog_ui::update::families_g::canvas_group` |
| 41,192 | 3 | `studyfrog_ui::update::import::import_group` |
| 41,112 | 3 | `studyfrog_ui::update::vault::flags_group` |
| 28,344 | 2 | `studyfrog_ui::update::browse::browse_group` |
| 26,888 | 2 | `studyfrog_ui::update::vault::tick_group` |
| 13,944 | 1 | `studyfrog_ui::update::step` |
| 13,896 | 2 | `studyfrog_ui::update::browse::editor_group` |
| 13,896 | 2 | `studyfrog_ui::update::browse::graph_group` |
| 13,896 | 2 | `studyfrog_ui::update::update` |
| 536 | 0 | `studyfrog_ui::update::vault::tick` |
| 24 | 0 | `studyfrog_ui::update::route::route` |

### Windows measurement (2026-12-24, `LODEGO_PROPT-IT`, current `main`)

Run on Windows 11 (`LODEGO_PROPT-IT`, `docs/hardware-profile-windows-ref.md`) with `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `llvm-objdump.exe` from `llvm-tools`, against `target/debug/deps/libstudyfrog_ui-622ac3437e0d7ced.rlib`. Unit tests (`python -m unittest discover -s scripts/measure`): **16 passed in 0.002s**.

Because `main` has moved past the original research note (the `&mut State` and boxing refactors of `TASK-0344`, `TASK-0345`, `TASK-0378`–`0382`, and `DEC-0050` are now landed), the table is rebuilt for current `main`:

| function | Windows frame (bytes) | copies | old research note (bytes) |
|---|---:|---:|---:|
| `studyfrog_ui::update::update` | **9,280** | 3 | 13,800 |
| `studyfrog_ui::hooks::around` | **1,984** | 4 | 122,768 |
| `studyfrog_ui::update::step` | **576** | 1 | 13,840 |

Filter `studyfrog_ui::update::` (Windows debug rlib, all functions):

| frame (bytes) | copies | name |
|---:|---:|---|
| 9,280 | 3 | `studyfrog_ui::update::update` |
| 2,000 | 4 | `studyfrog_ui::update::rehearsal::rehearsal_group` |
| 1,856 | 4 | `studyfrog_ui::update::families_c::people_group` |
| 1,712 | 4 | `studyfrog_ui::update::vault::open_group` |
| 1,616 | 2 | `studyfrog_ui::update::families_d::shell_group` |
| 1,584 | 4 | `studyfrog_ui::update::browse::browse_group` |
| 1,520 | 2 | `studyfrog_ui::update::families_b::exam_learn_group` |
| 1,392 | 2 | `studyfrog_ui::update::import::import_group` |
| 1,312 | 2 | `studyfrog_ui::update::families_f::tools_group` |
| 960 | 2 | `studyfrog_ui::update::vault::flags_group` |
| 960 | 3 | `studyfrog_ui::update::vault::recent_group` |
| 944 | 2 | `studyfrog_ui::update::families_a::setup_group` |
| 800 | 2 | `studyfrog_ui::update::families_e::study_group` |
| 768 | 0 | `studyfrog_ui::update::families_g::canvas_group` |
| 752 | 2 | `studyfrog_ui::update::vault::settings_group` |
| 576 | 1 | `studyfrog_ui::update::step` |
| 560 | 0 | `studyfrog_ui::update::vault::tick` |
| 552 | 1 | `studyfrog_ui::update::browse::editor_group` |
| 552 | 1 | `studyfrog_ui::update::browse::graph_group` |
| 96 | 0 | `studyfrog_ui::update::vault::tick_group` |
| 56 | 0 | `studyfrog_ui::update::route::route` |
| 16 | 0 | `studyfrog_ui::update::route::route_vault` |

## Resolution

Completed on 2026-12-24. `scripts/measure/frame_sizes.py` and its 16 unit tests run cleanly on Windows with `llvm-objdump.exe`, and the Windows debug rlib table has been rebuilt for current `main` (see above).
