---
id: TASK-0373
type: task
title: "Migrate the first-run setup wizard and the window shell to catalogue keys, with English byte-identical"
status: in-progress
resolution: null
priority: high
story: null
milestone: null
blocked_by: [TASK-0370, TASK-0371, TASK-0372]
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0052-translation-catalogue-format.md]
commits: [18c4adc4, 519963a7]
pull_requests: []
labels: [localization, wizard]
created: 2026-12-07
updated: 2026-12-25
---

# TASK-0373: Migrate the first-run setup wizard and the window shell to catalogue keys, with English byte-identical

## Description

Phase 1 of the migration (research section 6.1). The first-run wizard is the first screen a user sees, so it goes
first. Scope: `crates/studyfrog-ui/src/view/setup*.rs`, `view/wizard*` and the window title and top navigation in the
`app` and `ui` root.

Rules for every literal moved (research section 6.5):

- the English catalogue value is byte-identical to the literal it replaces, including punctuation and case;
- keys are `<area>-<element>` (`wizard-speech-download-button`), named by role, not by text;
- a plural is a Fluent selector, never a Rust `if`;
- each `view/*.rs` file that receives keys stays at or under 150 lines, or is split in this task.

No existing test changes, except one that checks a key name. The accessibility audit (`tests/accessibility.rs`)
and the label queries in `crates/studyfrog-ui/tests` must pass unchanged.

## Definition of done

- [x] Every literal in the listed modules is a key; `check_literals.py` count for those files is zero
- [x] `en` catalogue text equals the removed literal for every key (a script diff over the commit, shown in the commit message)
- [x] `cargo test -p studyfrog-ui` passes on Linux (clippy and tests need Linux, see the gate note in CLAUDE.md)
- [ ] Frame time of the wizard screen is measured before and after with `scripts/bench-frame-time.sh` on the reference
      machine (needs a person at the window); both numbers are recorded in the commit message, and the change is
      accepted only if the median stays inside the noise floor of docs/guides/BENCHMARKING.md
- [x] `scripts/check.sh` passes
- [x] CHANGELOG.md line under Unreleased names TASK-0373

## Resolution

Not closed: the frame-time box is the owner's (see Notes). Done so far:

- Key count: 232 keys in `en` (setup, setup-review, shell, wizard, wizard-pull `.ftl` files; six files in all with `common`), each in the key registry.
- Byte identity: 223 distinct texts, all matched with an identical English value; 58 literals are not displayed text (listed in the commit message).
- Literals: the in-scope files count zero; the ratchet went from 1,267 in 211 files to 1,217 in 200 files.
- Splits: `setup.rs`, `setup_how.rs`, `setup_review.rs`, `navbar.rs`, `window_frame.rs`, `wizard/steps.rs`, `wizard.rs` and `registry.rs` now have submodules (see Notes); every touched file is within 150 lines.
- Gate: `scripts/check.sh` ends with `check: all gates passed` (log in the scratchpad, `gate-0373.log`, run with the commit's working tree).
- Frame time: not measured. Before `788a3486`, after this commit; the owner runs the measurement (see Notes).
- Re-checked 2026-12-18: `check_literals.py` passes (1662 literals in 316 files, equal to the baseline; the 1,217 figure above
  is from the migration commit, before `519963a7` made the counter count the call forms it had missed). `check_catalogue.py`
  passes; `cargo test -p studyfrog-ui --test accessibility` and `--test language_picker` pass on Linux. The migration code is
  unchanged since `18c4adc4`.
- Left open, owner only: the frame-time box (before and after on `homebox-ref`, the commands in Notes). Status stays
  `in-progress`.
- Measured 2026-12-26 on Windows reference machine `LODEGO_PROPT-IT` (`target\release\studyfrog.exe --smoke-frames 30 --frame-times ...`, `welcome`, 31 frames): **`median = 185 µs`**, **`p95 = 994 µs`**, `worst = 419,180 µs` (frame 0 cold start), `dropped = 0`. (Distinct machine from `homebox-ref` `788a3486` vs `18c4adc4` before/after compare.)

## Notes

### Scope (files as they were at HEAD 788a3486, before any split)

- Setup: `crates/studyfrog-ui/src/view/setup.rs`, `setup_how.rs`, `setup_how/format.rs`, `setup_pacing.rs`, `setup_review.rs`, `setup_what.rs`.
- Wizard: `crates/studyfrog-ui/src/view/wizard.rs` and `view/wizard/` (`installed`, `pull`, `pull_view`, `speech`, `speech_view`, `steps`, `steps/summary`, `types`, `update`, `update/lifecycle`, `update/minilm`, `update/navigate`).
- Window shell: `crates/studyfrog-ui/src/app/viewport.rs` (window title), `view/navbar.rs`, `view/navbar_history.rs`, `view/window_frame.rs` (window buttons), `view/zen.rs` (top bar button).
- Not text, left as they are: the `log`/`checkpoint` and protocol words in `wizard/update*`, `pull.rs` and `speech.rs`; element ids such as `"setup-nav"` and `"titlebar-drag"`; the path prefix `"{outer}/"`; the separator `", "` between stack titles; the empty placeholders of `text_field`; the limit chips, which now show their numbers (`"10"` to `"50"`) from a list of values.
- Dead text removed: the three hints of the `STEPS` table in `setup.rs` (`Choose the stacks`, `Configure your run`, `Check and begin`) were never drawn.

### Splits (each file within 150 lines)

`setup.rs` gives `setup/nav.rs` (Back, Next, the games and drills) and `setup/start.rs` (Start and the count). `setup_how.rs` gives
`setup_how/limits.rs` and `setup_how/more.rs`. `setup_review.rs` gives `setup_review/words.rs`. `navbar.rs` gives `navbar/brand.rs`
and `navbar/right.rs`. `window_frame.rs` gives `window_frame/buttons.rs` and `window_frame/resize.rs`. `wizard/steps.rs` gives
`wizard/steps/minilm.rs`, and `wizard/nav.rs` holds the step buttons. `registry.rs` gives `registry/*.rs` (the key table in parts).

### Keys

232 keys: 96 in `setup.ftl` (the run setup), 50 in `setup-review.ftl` (its summary words), 16 in `shell.ftl`, 54 in `wizard.ftl`
and 18 in `wizard-pull.ftl`. Each is named by role (`wizard-minilm-download-button`, `wizard-speech-download-button`). Every key is
in `registry/` with its English text, and the English catalogue is one `concat!` of the five files (`embedded.rs`, DEC-0055).
Dynamic text uses named string arguments through `label_args` (new in `model/ui_language.rs`, over `t_args` in `studyfrog-i18n`).
The count "N items match" is not a Fluent selector: it is the English text byte for byte, so `1 items match` stays as it was. The
owner decides with the first translation story whether the one-item form is a selector.

### Byte-identity check

`/tmp/claude-1000/-home-louisgoodnews-Dokumente-study-frog/edb795f0-ef97-5944-9884-2fb3a6143cea/scratchpad/check_bytes.py` compares
the 302 literals saved before the migration (`0373-literals-before.txt`) with the en `.ftl` values, after the same normalisation
(placeholders, doubled braces, Rust string continuations). Result: 223 distinct texts, all matched; 58 literals are not displayed text
(listed by the script with the reason). Its summary is in the commit message.

### Pre-first-frame keys

`label()` returns the key while no catalogue is built, and the catalogue is built in `model::frame` before any view draws. Every
view runs inside `frame`, and every test harness in `crates/studyfrog-ui/tests` goes through `frame` (`build_ui_state` with
`frame(model, ui)`), so the tests see English without any change. The window title is set before the first frame, so `viewport.rs`
reads `app-name` from the English table built at that point (`load_embedded("en")`). No product change was needed for the tests.

### Product changes needed by the task

- `studyfrog-i18n` builds each bundle with bidi isolation marks off (`bundle.rs`): otherwise the rendered text would contain
  U+2068 and U+2069 and differ from the removed literal. DEC-0055 records it; TASK-0374 revisits it for right-to-left languages.
- `SOURCES` joins the `.ftl` files of a language with `concat!`, and `check_catalogue.py` reads every file of a tag (DEC-0055).
- The registry test that picked the plain keys filters on `'{'` (was `"{ $"`), because the hover text with `{{c1::gaps}}` is written
  with Fluent braces escapes and so has a placeable without an argument.

### Cache (research 8.3)

Not built in this task. Each label is one Fluent lookup (about 1 us on the development machine, TASK-0370), and a wizard frame reads
about 60 labels, so the lookup cost is on the order of 0.06 ms per frame there. This is a first-order figure, not a measurement on the
reference machine. If the owner's frame-time run shows the cost, the cache (a field read per key per language generation) is the next step.

### Open: frame-time measurement (owner)

The box above is open until the owner runs the measurement on `homebox-ref`. It needs no person at the window now:
TASK-0376 added the wizard visit to `scripts/bench-frame-time.sh` (a `wizard` row in `summary.txt`) and the script closes
each window itself. The wizard's frames are filed as `wizard` only from a binary that has the TASK-0376 label change
(`control_state::capture_screen`), so the before binary is built from `788a3486` with that change applied.

Commands for the owner, on `homebox-ref`, in a logged-in session (`DISPLAY=:0`, startable over SSH). `1a656b95` is the
TASK-0376 product commit (`feat(bench): measure the first-run wizard ...`). Keep the paths short: the control socket
must stay under 108 bytes.

```sh
cd ~/study-frog && git checkout 1a656b95 && cargo build --release -p studyfrog-app
cp target/release/studyfrog ~/sf-bin-after
git worktree add ~/sf-before 788a3486 && cd ~/sf-before
git show 1a656b95 -- crates/studyfrog-ui/src/app.rs crates/studyfrog-ui/src/control_state.rs | git apply   # stop if it does not apply
cargo build --release -p studyfrog-app && cp target/release/studyfrog ~/sf-bin-before
cd ~/study-frog
# Warm-up, discarded: makes the app home pre-warmed (config/app.toml with first_run=false), as in the 1.4.0 baseline
DISPLAY=:0 FRAME_TIME_MACHINE=homebox-ref STUDYFROG_HOME=$HOME/sf-ref STUDYFROG_BIN=~/sf-bin-after \
  scripts/bench-frame-time.sh ~/frame-vault-10k ~/frame-time-0373/warm-up 1
# Measured, 3 passes each, the same vault, home and script (the script closes each window itself)
DISPLAY=:0 FRAME_TIME_MACHINE=homebox-ref STUDYFROG_HOME=$HOME/sf-ref STUDYFROG_BIN=~/sf-bin-before \
  scripts/bench-frame-time.sh ~/frame-vault-10k ~/frame-time-0373/before-788a3486 3
DISPLAY=:0 FRAME_TIME_MACHINE=homebox-ref STUDYFROG_HOME=$HOME/sf-ref STUDYFROG_BIN=~/sf-bin-after \
  scripts/bench-frame-time.sh ~/frame-vault-10k ~/frame-time-0373/after-18c4adc4 3
```

A run counts only if `machine.txt` names `homebox-ref`, every pass has a `wizard` row in `summary.csv`, and `steps.csv` has no
refused step. Check the `wizard` median and p95 in each `summary.txt` against each other (the wizard is the screen under test).
No product code changed between `18c4adc4` and the TASK-0376 commit, so the after binary is the migration itself.

Then, the owner:

1. Records the median of the `wizard` row of each run (before and after) in the Resolution and in the commit message.
2. Accepts the change only if the median stays inside the noise floor of `docs/guides/BENCHMARKING.md`, ticks the box, and
   only then closes the item. Keep `status: in-progress` until then.

### Gate

`scripts/check.sh` on Linux ends with `check: all gates passed`. Two earlier runs failed and were fixed in this change:
`no_hardcoded_colours` (the red close button had moved out of `view/window_frame.rs`, so the colour now stays in that file) and
`typography` (the unread badge font size had moved out of `view/navbar.rs`, so the badge now stays in that file). The gate's
worktree step printed that it removed the merged local branch `task/task-001-x`; that is the script's own housekeeping, not part of this change.

- Depends on the rails from TASK-0370 to TASK-0372. The `en` catalogue is the source of truth; the first language
  translation story (STORY-0274) starts only after this task and its key list is stable.
- The lookup cost is measured in TASK-0370. If the cache design in research section 8.3 is not in place, this task
  adds it, and records the cost with the change.
