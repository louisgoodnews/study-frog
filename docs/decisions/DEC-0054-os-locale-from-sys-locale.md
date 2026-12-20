# DEC-0054: The OS locale comes from sys-locale; negotiation reuses studyfrog-i18n

- **Status:** accepted (DEC-0123, 2026-12-20; the picker's naming question stays open)
- **Date:** 2026-12-09
- **Decided by:** proposed by the TASK-0371 agent; the owner (Louis) to accept
- **Research:** `docs/research/fluent-catalogue-strategy.md` section 4.4 (the `auto` setting) and owner decision 6 (section 8.3); DEC-0052 (the catalogue format, which left the locale crate to this task)
- **Items affected:** TASK-0371 (the `language` key and the Settings picker), TASK-0370 (the i18n crate, whose negotiation is reused), EPIC-087
- **ADR:** `docs/adr/0019-ui-depends-on-the-translation-catalogue.md` (the new dependency edge and the crate that reads the locale)

## Question

`language = "auto"` must read the operating system's locale. The workspace forbids `unsafe`, so a Win32 or Cocoa call
written in our code needs an ADR. Which crate reads the locale, and does language negotiation use `fluent-langneg` 0.13.1
(in `Cargo.lock` through `fluent-bundle`) or the negotiation already in `studyfrog-i18n`?

## Options

1. **`sys-locale` 0.3.2 (chosen).** MIT OR Apache-2.0. One small crate, 777 lines in total, with no dependency on Linux,
   macOS or Windows; some targets depend on `libc`, which is already in the lock. Its `unsafe` is inside its own platform
   modules (seven uses in total: the Windows `GetUserPreferredUILanguages` call and the Apple calls); our code
   stays `unsafe`-free. Platforms: Windows, macOS, Linux and other Unix (from `LC_ALL`, `LC_MESSAGES`, `LANG`),
   and wasm with the `js` feature. Not in `Cargo.lock` yet; it is in the local registry cache.
2. **A hand-written reader in `studyfrog-i18n` or `studyfrog-ui`.** On Linux, reading `LANG` takes ten lines. Windows needs
   `GetUserPreferredUILanguages` through `unsafe`, which the workspace forbids, so it would need its own ADR and a
   `#![allow(unsafe_code)]` exception. Rejected: it reimplements the platform layer that sys-locale already covers.
3. **Environment variables only (`LC_ALL`, `LANG`).** No new crate. Windows has no such variables by default, so the
   `auto` setting would fall back to English on every Windows machine. Rejected: the first user base is Windows.
4. **`fluent-langneg` 0.13.1 for negotiation.** Already in the lock, and it implements the matching the Fluent project
   recommends. Rejected for now: `studyfrog-i18n` already has `negotiate::choose` (exact tag, then the same primary language,
   then English), which gives the behaviour this task needs (`de-AT` to `de`, `de-DE` with no German catalogue to English).
   Adding `fluent-langneg` as a direct dependency would add no behaviour the tests need. It can be adopted later, for example
   when a language has regional variants with their own catalogues.

## Decision

1. The OS locale is read with `sys-locale` (option 1), in `studyfrog-ui` only, once at start-up (`model::ui_language::system_locale`).
   The value is passed on as data, so tests give their own locale.
2. Negotiation is `studyfrog_i18n::requested_tag` (the setting, or the normalised OS locale) followed by the existing
   `negotiate::choose`. `fluent-langneg` is not adopted in this task.
3. `studyfrog-config` stores the `language` key as text and checks only its form: `auto` (not written, the default) or a
   BCP 47 tag with a 2- or 3-letter language and subtags of up to eight letters or digits. Whether a catalogue exists for the
   tag is decided when the catalogue is built, where a missing one falls back to English. Config therefore does not depend
   on `studyfrog-i18n`. `klingon` is rejected as an unknown value; `de-AT` and `en` are accepted.

## Rationale

sys-locale is the small, established buy the research named, and it covers the three platforms StudyFrog ships on.
Our negotiation already exists and is tested, so the cheapest correct choice is to reuse it (P10: build what we have; buy
only the hard platform layer).

## Consequences

- One new external crate, `sys-locale`, in `Cargo.lock` and in `studyfrog-ui`. Its licence is compatible with the project's
  (`MIT OR Apache-2.0`). Owner to accept.
- `studyfrog-ui` gains the dependency on `studyfrog-i18n` (ADR 0019).
- `scripts/check-deps.sh` could not read crate names with digits (`studyfrog-i18n` was read as `studyfrog-i`); its pattern is
  widened to `[a-z0-9]+`. No dependency was allowed by the wider pattern that the narrow one would have rejected.
- Not decided: the native names of languages in the picker (only English is shipped; the picker shows a tag without a name).
