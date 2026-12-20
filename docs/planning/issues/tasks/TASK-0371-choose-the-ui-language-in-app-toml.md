---
id: TASK-0371
type: task
title: "Choose the UI language in app.toml, with an OS-locale default and a Settings picker"
status: done
resolution: completed
priority: high
story: null
milestone: null
blocked_by: [TASK-0370]
blocks: []
relates_to: [EPIC-087]
duplicate_of: null
references: [docs/research/fluent-catalogue-strategy.md, docs/decisions/DEC-0052-translation-catalogue-format.md, docs/decisions/DEC-0054-os-locale-from-sys-locale.md, docs/decisions/DEC-0123-accept-dec-0054-and-adr-0019.md]
commits: [f28c2017, d01054c3]
pull_requests: []
labels: [localization]
created: 2026-12-07
updated: 2026-12-18
---

# TASK-0371: Choose the UI language in app.toml, with an OS-locale default and a Settings picker

## Description

Phase 0 (research section 4.4). Add a `language` key, default `"auto"`, to `app.toml` (crate `studyfrog-config`, which
owns `app.toml`). `"auto"` reads the operating system locale and maps it through language negotiation to a catalogue
language, falling back to English. A value such as `"de"` selects German when a German catalogue exists.

The picker in Settings lists the languages in the catalogue table. With only English in the table after this task,
the picker shows English only, and selecting it changes nothing visible. The change must take effect without a
restart, because `Catalogue` is rebuilt or swapped on change (research section 8.3).

Two choices are open and must be made in this task with a note in its Notes section: which crate reads the OS
locale (the workspace forbids `unsafe`, so a Win32 call written in our code is not allowed without an ADR; the
candidates are `sys-locale` and a small existing crate already in `Cargo.lock`), and whether negotiation uses
`fluent-langneg` 0.13.1 (already in the lock through fluent-bundle).

## Definition of done

- [x] `app.toml` accepts `language = "auto"` and `language = "en"`; an unknown value is a config error that names the key
      (unit test in `studyfrog-config`)
- [x] With `LANG`-style locale set to `de-DE` on the test machine and no German catalogue, `auto` resolves to English
      (unit test with the locale passed in as a value, not from the environment: `std::env::set_var` is denied by clippy.toml)
- [x] Changing the language in Settings takes effect on the next frame, measured by a `studyfrog-ui` test that switches
      the language and reads a label (`crates/studyfrog-ui/tests`)
- [x] The crate chosen for the OS locale and its licence are recorded in the Notes section and in a DEC file (owner to accept; owner acceptance of DEC-0054 is still open)
- [x] `scripts/check-deps.sh` passes with any new edge recorded
- [x] CHANGELOG.md line under Unreleased names TASK-0371

## Resolution

Completed on 2026-12-18.

- Key: `language` in `app.toml`, default `auto` (absent in the file when it follows the OS). Accepted values: `auto`,
  `en`, and any language tag whose form is valid (`de-AT`); an unknown form (`klingon`) is a config error naming `language`.
- Locale crate: `sys-locale` 0.3.2 (MIT OR Apache-2.0), recorded in DEC-0054 (owner acceptance still open there). Negotiation
  is our `studyfrog-i18n` `negotiate::choose`, not `fluent-langneg`.
- Settings: a Language picker on the Appearance tab. It lists "Follow the system language" and the catalogue languages
  (English only today). Changing it takes effect on the next frame; `model::ui_language::sync` rebuilds the catalogue only when
  the setting or the OS locale changes.
- Verified 2026-12-18 on the development machine: `cargo test -p studyfrog-config` (all pass, including the `language` form
  tests), `cargo test -p studyfrog-ui --test language_picker` (4 passed, incl. the live switch and `de-AT` to German with a
  test catalogue), `cargo clippy -p studyfrog-config --all-targets -- -D warnings` and `cargo fmt --check` clean.
- Open, not blocking this item: the owner's acceptance of DEC-0054 and ADR 0019 (see Notes).

## Notes

- The decision to record the locale crate goes in `docs/decisions/` as a DEC file, per the project rule (owner decision
  6 in the research document).
- Negotiation details (tag fallback from `de-AT` to `de`) are part of the unit tests above.
- **Locale crate (P10, DEC-0054, proposed).** Chosen: `sys-locale` 0.3.2, MIT OR Apache-2.0, 777 lines, no dependency on
  Linux, macOS or Windows (some targets pull in `libc`, already in the lock). Its `unsafe` is inside its platform modules; our
  code has none. Rejected: a hand-written reader (the Windows call needs `unsafe`, which the workspace forbids); reading
  `LANG` only (Windows has no such variable); `fluent-langneg` for matching (not adopted, see below).
- **Negotiation.** `studyfrog-i18n` `resolve::requested_tag` turns the setting (or the normalised OS locale, `de_AT.UTF-8`
  to `de-AT`; `C` and `POSIX` to English) into a tag, then the existing `negotiate::choose` (exact tag, then the same
  language, then English). `fluent-langneg` is not a direct dependency: `choose` already gives `de-AT` to `de` and a
  German locale with no German catalogue to English.
- **Layering (ADR 0019).** `studyfrog-config` checks only the form of the tag (a 2- or 3-letter language, then subtags of
  1 to 8 letters or digits), so `auto`, `en`, `de-AT` pass and `klingon` is an error naming `language`; it does not depend
  on i18n, and whether a catalogue exists is decided when it loads. `studyfrog-ui` gains the `i18n` edge; `check-deps.sh`
  is widened to crate names with digits (it read `studyfrog-i18n` as `studyfrog-i`).
- **Settings and the live switch.** The picker is in the Appearance tab, not General: General is not in `SHOWN`, and
  showing it changes the default tab, which an existing test pins. `AppSettings.language` is `None` for `auto` (not written).
  `model::ui_language::sync` runs once a frame before drawing and rebuilds the catalogue only when the setting or the OS
  locale differs from what it was built for, so an unchanged frame allocates nothing.
- **Test.** `crates/studyfrog-ui/tests/language_picker.rs` gives the state a test-only catalogue with a German heading
  (`use_sources`), sends `Msg::Language` and reads the heading on the next frame; it also clicks a language in the picker,
  and checks that a `de-AT` locale with `auto` shows German. Only the picker's heading and automatic option are translated;
  the rest of the app is still English.
- **Line limits.** `lib.rs` and `view/mod.rs` are on the baseline at 250, so the module is declared from `model.rs`. To
  keep `state.rs`, the UI `app.rs` and core `settings.rs` within their limits, items moved out: `with_opened_vault` to
  `settings_vault.rs`, `in_range` to `values.rs`, `viewport_for` to `app/viewport.rs`, `Notice` and `NoticeKind` to
  `state/types.rs`. One existing config test literal needed `language: None`.
- **Dependency on TASK-0370.** TASK-0370 is still in progress (its reference-machine bench is open); this task builds on
  the crate as committed in `da34b295`.
- **Status.** Closed on 2026-12-18: every check in the Definition of done is met. The owner's acceptance of DEC-0054 and
  ADR 0019 is a separate owner step and is still open in those documents.
