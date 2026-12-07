# EPIC-086: how to make State cheaper to pass by value

Status: research note, 2026-12-07. Written against `origin/main` at `06bd0f07`. It supports EPIC-086, BUG-0064,
TASK-0335 and the proposal DEC-0050. No product code changed.

## Question

EPIC-086 asks for a way to make `State` (`crates/studyfrog-ui/src/state.rs`) cheap enough to pass by value that a
debug build's first frame fits the default 1 MB main-thread stack on Windows. Which option gets there with the
fewest changes, and how much of the stack criterion do the numbers support?

## Short answer

Convert the functions that hold the large by-value frames to in place (`&mut State`), largest first, and then the
dispatch spine (`hooks::around`, `update::step`, the `Group` type) last. Boxing the large fields (DEC-0050) shrinks
`State` but does not remove the per-arm frames that dominate the stack, so it is a poor first move for the stack.
The static frame sum on the worst message path is about 491 KB (about half of 1 MB) before the draw path, which
this research did not measure. So the stack criterion is not shown to be met here, and the numbers say the
remaining risk is in the draw path and in measured stack depth, not in the update path alone.

## Current state

### Facts found on main

- `.cargo/config.toml` does not exist on `origin/main`. The interim 4 MB main-thread stack was removed. The brief
  for this research said it was still in place; that is out of date. BUG-0064 is `fixed` (resolution dated
  2026-12-05, after a manual run of 60 screens on the 1 MB stack, not reproduced here).
- `State` size: `size_of::<State>()` = **13,248 bytes** on main (the brief said about 16 KB; that was
  before `rehearse` was boxed).
- `rehearse` is already `Box<Rehearse>` (8 bytes). `prompt_run`, `recall` and `match_state` are boxed too.
- The dispatch path is `update::update` -> `hooks::around(state, msg, step)` -> `update::step` -> a `Group`
  (`fn(State, Msg) -> (State, Vec<Effect>)`) chosen by `route::route`. Every group takes `State` by value.
- 199 functions take `State` by value, 208 mention the return type `(State, Vec<Effect>)`, and 342 take `&mut State`.
  390 source files mention `State`.

### Method (frame sizes)

Same method as TASK-0335: `llvm-objdump -d -C` on the debug rlib, reading each function's prologue. The frame is
the immediate in `subq $N, %rsp`, or the `movl $N, %eax` before `subq %rax, %rsp` after `__chkstk`, read from the
first 30 instructions. The extractor is `state_frame_sizes.py` in the research scratchpad (not committed; TASK-0342
turns it into a repeatable script).

- Toolchain: rustc 1.99.1 (`x86_64-pc-windows-msvc`), Windows 11, `llvm-objdump` from the same toolchain.
- Build: `cargo build -p studyfrog-ui` (debug, `CARGO_TARGET_DIR` outside the repo), rlib
  `libstudyfrog_ui.rlib`, 2,031,409 lines of disassembly, 58,533 symbols with a frame.
- Four symbols appear more than once (`__rust_try` and two helpers, `tracing_core` `metadata`). None is in a table here. For repeated symbols the maximum frame is used.
- Limits: the frame is the local reservation only. Pushed registers, the return address and any dynamic stack
  use are not included. Sizes are bytes; TASK-0335 used the same bytes (its KB are decimal).
- Not the reference machine (homebox-ref). The owner's reference results are separate and are not used here.

### Size of State (probe, debug test profile, `cargo test -p studyfrog-ui`)

Measured with `size_of_val` of each field of `State::default()` in a temporary integration test (deleted before
commit).

| Field | Bytes |
|---|---:|
| `State` (total) | 13,248 |
| `planner` | 1,360 |
| `editor` | 1,536 |
| `agent` | 1,416 |
| `pdf` | 1,000 |
| `reports` | 744 |
| `library` | 624 |
| `diary` | 608 |
| `classroom` | 480 |
| `graph` | 400 |
| `help`, `folders`, `canvas` | 368 each |
| `app` | 312 |

Boxing the five largest remaining fields (`editor`, `agent`, `planner`, `pdf`, `reports`) would remove 6,056 bytes
and add 40 (five pointers): about 7.2 KB by arithmetic. This is arithmetic from the probe sizes, not a measured
after-state.

### Frame sizes (debug, bytes)

Dispatch path (every message):

| Function | Frame |
|---|---:|
| `update::update` | 13,800 |
| `hooks::around` | 122,768 |
| `hooks::after` | 224 |
| `update::step` | 13,840 |
| `update::route::route` | 56 |
| `families_a::setup_group` | 80,496 |
| `families_b::exam_learn_group` | 81,008 |
| `families_c::people_group` | 81,184 |
| `families_d::shell_group` | 81,168 |
| `families_e::study_group` | 80,368 |
| `families_f::tools_group` | 80,800 |
| `families_g::canvas_group` | 53,696 |
| `rehearsal::rehearsal_group` | 68,144 |
| `import::import_group` | 40,816 |
| `browse::browse_group` | 28,096 |
| `browse::editor_group`, `browse::graph_group` | 13,800 each |
| `vault::open_group` | 94,608 |
| `vault::recent_group` | 67,472 |
| `vault::settings_group` | 93,600 |
| `vault::flags_group` | 40,704 |
| `vault::tick_group` | 13,360 |

Largest by-value bodies in `studyfrog_ui` (15 functions over 100 KB; 74 over 50 KB):

| Function | Frame |
|---|---:|
| `planner::exam_sched::update_impl::update` | 179,616 |
| `view::wizard::update::update` | 159,968 |
| `run_update::update` | 148,016 |
| `update::vault::tick` | 146,528 |
| `vault_ui::vault_opened` | 138,912 |
| `editor::update` | 134,960 |
| `hooks::around` | 122,768 |
| `poll_ui::vault_polled` | 121,760 |
| `agent_chat::send_chat_message` | 120,624 |
| `run_update::choice::update` | 120,208 |
| `setup::case::check::submit` | 110,400 |
| `agent_run::send_wiki` | 107,824 |
| `agent_run::chat` | 107,248 |
| `setup::mock_exam::update` | 106,416 |
| `editor::loaded::loaded` | 101,296 |

TASK-0335 started with 23 functions over 100 KB; there are 15 now.

In-place functions (already converted), for comparison:

| Function | Frame |
|---|---:|
| `modal::update` | 27,104 |
| `setup::memory::update` | 26,640 |
| `homework_apply::apply` | 7,664 |
| `achievements::apply` | 4,832 |
| `library_bulk::apply::apply` | 4,528 |
| `diary_apply::apply` | 4,256 |
| `learn_editor::apply` | 2,192 |
| `kanban::apply` | 1,168 |
| `editor::apply` | 912 |
| `browse::apply` | 864 |

The in-place bodies are 0.8 KB to 7.7 KB. Their by-value counterparts were 100 KB to 200 KB before TASK-0335
(TASK-0335 Progress section). This is the main measured evidence.

### Static chain estimate (not a measured stack depth)

Summing frames along two real call chains (verified call edges: `rehearsal.rs:15` calls
`run_update::choice::update`; `planner.rs:134` calls `exam_sched::update`, which calls `update_impl`):

- Rehearsal chain: `update` 13,800 + `around` 122,768 + `step` 13,840 + `rehearsal_group` 68,144 +
  `run_update::choice::update` 120,208 = **338,760**.
- Planner chain: `update` 13,800 + `around` 122,768 + `step` 13,840 + `study_group` 80,368 +
  `planner::update_one` 80,320 + `exam_sched::update_impl::update` 179,616 = **490,712** (the `planner::update` and
  `exam_sched::update` wrappers are not in the table and are excluded).
- Vault tick chain: `update` + `around` + `step` + `vault::tick_group` 13,360 + `vault::tick` 146,528 = **310,296**.

Sum of all frames on the worst chain: about 491 KB, about 47% of 1,048,576 bytes. This excludes the egui draw path
(`view::draw` and its callees), the Windows and Rust runtime frames, and any frames under the pushed-register
overhead. The BUG-0064 resolution reports a manual 1 MB run of the screens it lists; this research did not repeat that run.

## Options

| Option | Stack need (debug) | Copy cost (release) | Call sites and files | Behaviour risk | Fits 150-line rule |
|---|---|---|---|---|---|
| 1. Box the large fields, keep by-value signatures (DEC-0050) | Shrinks `State` about 45% (13.2 KB to about 7.2 KB, arithmetic). Frame effect not measured. Per-arm frames are unchanged in kind, so the gain is proportional at best. | Less data moved per call; not timed. | About 158 call sites for the five fields (EPIC-086 estimate). Struct-update sites need `*`. | Low. Same values, on the heap. | Yes |
| 2. `&mut State` through update functions, in place | Measured: in-place bodies 0.8 to 7.7 KB against 100 to 200 KB by value. Largest reduction per change. | No copy of `State` per call; not timed. | About 199 by-value functions in 390 files; 342 `&mut` already. Done in steps (TASK-0335). | Medium per function, mechanical; behaviour tests exist. | Yes (each `apply` is small) |
| 3. Split `State` into sub-states per update function | Each call copies only its sub-state. Frame effect not measured; arms still hold temporaries. | Smallest copies. | Largest: every struct literal and field path. Needs an ADR. | High (many call sites, state ownership). | Needs a design pass |
| 4. (added) Change only the `Group` type, convert groups mechanically | Groups are 13 to 81 KB; the spine `around` (122.8 KB) is untouched. Little gain alone. | Not timed. | 9 group functions plus `route.rs`, but their by-value callees stay (callee frames still count). | Low, but it moves the problem. | Yes |
| 5. (added) Keep `State` by value at the top; `&mut` boundary at callees (2) first, then the spine | Callees to about 8 KB each; spine converted last. Worst static chain falls from about 491 KB to an estimated 250 to 310 KB, then the spine to about 150 KB less. | Not timed. | Top 15 frames plus spine: about 20 functions, in steps. | Medium; each step tested. | Yes |

Option 5 is option 2 applied in the order that the measurements favour. It is the recommendation below.

## Dispatch path analysis

- `update::update(state, msg)` calls `hooks::around(state, msg, step)`. Both take `State` by value. `around` loops
  over `step`, moving `State` in and out on every message, and holds two `State`s (`state` and `next`). Its frame,
  122.8 KB, is the largest fixed cost on every message path.
- `step` takes `(State, Msg)` by value and calls `route::route(&msg)` to get a `Group`. `route` returns a function
  pointer and is cheap (56 bytes). `step` itself is 13.8 KB.
- The `Group` type is `fn(State, Msg) -> (State, Vec<Effect>)`. Changing only this type forces every group to take
  `&mut State`, but each group calls its feature update by value, so the feature frames still count. This is why
  option 4 alone does not help.
- Converting the callees first (option 5) works without changing `Group` or `around`: a by-value group can call an
  in-place function as `callee(&mut state, msg)`. So the callee frames fall first, and the spine can follow.

## Recommendation

Use option 5: convert the callees that hold the largest frames on the worst chains to in place (`&mut State`,
TASK-0344 to TASK-0346), then convert the dispatch spine (`hooks::around`, `update::step`, `Group`) to `&mut State`
(TASK-0345). Measure every step with the frame script (TASK-0342). Do not box fields for the stack now; keep
DEC-0050's boxing for later if the copy cost proves important.

Reasons:

1. The measured in-place bodies are 0.8 to 7.7 KB, against 100 to 200 KB by value. Only option 2 reduces the frames
   by an order of magnitude, measured.
2. Boxing removes about 6 KB of `State` (about 45%), but the frames are dominated by per-arm temporaries and the
   spine, not by the size of the `State` alone. The frame effect of boxing was not measured.
3. The change is mechanical and per function, which fits the 150-line rule and the existing TASK-0335 pattern.
4. It keeps the `Group` and `around` signatures until the callees are done, so each step is small.

## Risks

- The estimated chain sums use frame sizes only. Real stack depth can be higher (registers, egui draw frames). The
  draw path is not measured here. The BUG-0064 manual run is not a measured stack depth.
- In-place bodies were measured as 0.8 to 7.7 KB here; TASK-0335's older figures were for wrappers. Converting a
  function may move work into a new by-value wrapper; the frame script must be run after each step.
- Behaviour: 342 `&mut State` sites already exist; the risk is in the many arms that return effects after moving
  state. Tests exist (`cargo test -p studyfrog-ui`; TASK-0335 notes 51 of 52 passing, with one unrelated path test failing).
- Release copy cost is not measured. DEC-0050's claim that the copy cost scales with `State` size is true in
  principle, but no timing was taken, so the claim stays unmeasured.

## What would change the recommendation

- A measured peak stack on the Windows 1 MB run (TASK-0343) showing the draw path, not the update path, is the
  largest term. Then the draw path becomes the first target.
- If converting the top callees does not shrink their frames to about 8 KB (for example, because wrappers stay by
  value), option 3 (sub-states) becomes the stronger candidate, after an ADR.
- A release-build timing showing `State` moves dominate a frame-rate or update cost would make the boxing and
  sub-state options worth doing for speed, not for the stack.

## Open questions for the owner

1. BUG-0064 is `fixed` on main, but this research did not run the app on the 1 MB stack. Should the stack criterion
   be re-measured (TASK-0343) before EPIC-086 closes?
2. Accept the decision record as DEC-0053 (number reserved here; DEC-0052 may be taken by another agent).
3. Keep DEC-0050 boxing steps 2 and later, or drop them in favour of option 5?
4. Is a release timing wanted for the copy-cost claim, and on which machine (the reference machine homebox-ref was
   not used here)?

## Planning items

- TASK-0342: repeatable frame-size script (measures the rlib, prints the table in this note).
- TASK-0343: peak main-thread stack on the Windows 1 MB debug run (draw path included).
- TASK-0344: convert the largest frames on the worst chains (planner, wizard, run_update) to in place.
- TASK-0345: convert the dispatch spine (`around`, `step`, `Group`) to `&mut State`.
- TASK-0346: convert the remaining functions over 100 KB on the other chains.

DEC-0050 gained measured notes in its Consequences and Options sections; its status is unchanged.
