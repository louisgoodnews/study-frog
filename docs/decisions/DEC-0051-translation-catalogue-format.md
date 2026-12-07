# DEC-0051: Translation catalogue format (Fluent via fluent-bundle)

- **Status:** proposed (not accepted; owner to decide)
- **Date:** 2026-12-07
- **Decided by:** the research agent for EPIC-087, for owner review
- **Research:** EPIC-087 (localize StudyFrog); string inventory and crate survey of 2026-12-07 on branch `localization-catalogue-research`
- **Items affected:** EPIC-087, STORY-0274 to STORY-0319 (one translation story per language)
- **ADR:** none yet; choosing a dependency for text handling does not change the architecture on its own. Write an ADR if the owner accepts a lookup layer that every crate depends on.

## Question

EPIC-087 requires every user-visible string to come from a translation catalogue, and requires the catalogue format to be
recorded before the first of the 46 language stories starts. Which format should StudyFrog use?

## Inventory (approximate)

Method: a regex over `crates/studyfrog-ui/src` counting string literals that are the first argument of egui calls
(`ui.label`, `ui.button`, `ui.heading`, `ui.add`, `RichText::new`, `Label::new`, `Button::new`, `on_hover_text`,
`on_disabled_hover_text`, `hint_text`, and similar). Multi-line calls, strings held in variables, `format!` text
and text built in other crates are missed, so treat the figures as a lower bound for the UI and an estimate only.

- **studyfrog-ui:** about 1,350 literal sites in 764 `.rs` files (220 files contain at least one such site).
  - `view/` holds 1,347 of them. The largest groups are `view/` root files (969), `view/diary` (58),
    `view/folders` (47), `view/pdf` (34), `view/games` (33), `view/item_details` (33), `view/console` (32),
    `view/library_bulk` (22), `view/wizard` (19), `view/stack_view` (15).
  - The 15 largest files by site count: `view/console/jobs.rs` (23), `view/library_bulk/menus.rs` (22),
    `view/learn_editor.rs` (21), `view/pdf_arrange.rs` (19), `view/folders/toolbar.rs` (18),
    `view/diary/editor.rs` (17), `view/modal_transfer.rs` (16), `view/exam_scheduler.rs` (16),
    `view/stack_view/more.rs` (15), `view/setup.rs` (15), `view/pdf/more_menu.rs` (15),
    `view/homework_form_view.rs` (15), `view/settings_appearance.rs` (14), `view/reports_leeches.rs` (14),
    `view/classroom_drawer.rs` (14).
  - 209 of the 764 UI files are longer than 150 lines.
- **Other crates that produce user-facing text (heuristic: `format!` and capitalised literals, not checked one by one):**
  studyfrog-service about 399 (includes logs and paths, so the user-facing share is unknown), studyfrog-core about 79,
  studyfrog-rehearsal about 61, studyfrog-speech about 42, studyfrog-achieve about 41, studyfrog-calendar about 19,
  studyfrog-report about 10, studyfrog-app about 7, studyfrog-board about 6, studyfrog-candle about 4.
  Only 12 `#[error("...")]` attributes exist in the workspace, so most error text is built with `format!`.
- There is no existing i18n code in `crates/`. Nothing mentions fluent, gettext or a catalogue except
  `model_catalog` and `catalog` (which are model and content lists, not translations).

## Options

1. **Fluent (`fluent-bundle` 0.16, with `unic-langid`).** Messages live in `.ftl` files, one per language. It has
   plural and grammatical-case selectors from CLDR plural rules, and placeholders. Pure Rust, no system libraries.
   Licence Apache-2.0 OR MIT. Maintained by the Project Fluent team (Mozilla origin, `projectfluent/fluent-rs`).
   About 27.7 million downloads. Cost: we write a small lookup and loader layer; the `.ftl` syntax is new to translators.
2. **Fluent with templates (`fluent-templates` 0.15.1).** Wraps Fluent with a `static_loader!` macro that embeds the
   `.ftl` files at compile time and provides a lookup. Licence MIT OR Apache-2.0. Less code for us, but a smaller
   user base (about 1.5 million downloads), a macro-heavy API, and one more layer to track when Fluent changes.
3. **gettext (`gettext-rs` 0.9.0, or the pure-Rust `gettext` 0.4.0).** `.po` files that translators already know,
   with `ngettext` for plurals. `gettext-rs` (MIT) binds the C gettext library through `gettext-sys`, so it needs
   that library at build and run time. This is the main concern on Windows, which I could not verify (see below).
   The pure-Rust `gettext` crate was last updated in 2019 and should not be chosen without further checks.
4. **Plain TOML or JSON table per language, with our own lookup.** Least external code and the simplest files for
   translators. But plural rules and cases would have to be written by us, for every language, which is exactly the
   hard general problem the build-vs-buy rule (CLAUDE.md, P10) says to leave to a crate.

## Decision

Recommend option 1: Fluent through `fluent-bundle`, with `unic-langid` for language tags, plus a thin StudyFrog
lookup function. Proposed layout: `assets/locales/<tag>/studyfrog.ftl` (or several `.ftl` files per area), English as
the source language, and a fallback to English for any missing key.

Reason: it is the only option that gives correct plurals and grammatical cases for many languages without us writing
the rules, it runs on Windows with no system libraries, and it is licensed for a closed or open distribution.

## Rationale

- Plurals and cases are where a home-grown table fails. Ukrainian, Polish, Arabic and Russian each need more than two
  plural forms, and a hand-written table would be wrong for them without CLDR data.
- gettext's `.po` workflow is familiar, but its Rust route depends on a C library. I did not verify whether
  `gettext-sys` builds on the MSVC toolchain without a separately installed gettext. If the owner prefers `.po`, that check
  comes first.
- `fluent-templates` would save boilerplate but is a higher-level layer over the same crate. We can adopt it later
  without changing the `.ftl` files, so starting with `fluent-bundle` keeps the choice open.
- Build-vs-buy (P10): the hard parts (plural rules, selectors, placeholder formatting) are kept in a crate. What we
  build is the loader, the key lookup, the fallback, and a test that every key in English exists in every language.

## Consequences

- **Language stories (46, STORY-0274 to STORY-0319):** each one adds one `.ftl` set and one entry in the Settings
  language list. None of them should change the format. A key-coverage test (every English key present, no unknown
  keys) should be in place before the first story, so each story can be checked mechanically.
- **Conversion work:** about 1,350 UI literal sites, plus the user-facing text in other crates, must move to keys.
  That work is not in the planning tree as far as I checked. It needs its own stories, probably one per UI module, and
  it should land before the translation stories so that the stories translate real keys.
- **150-line limit (CLAUDE.md):** the Rust lookup module and any loader must fit in 150 lines and carry `///` comments
  and `docs/src/` pages. The `.ftl` files are data, not Rust, but one file with about 1,350 messages would be far longer
  than 150 lines. The owner must decide whether the limit applies to catalogue data. Proposed: it does not, but each
  `.ftl` file is split by UI area so that no file is above about 300 lines, and a check script enforces that.
- **Performance (CLAUDE.md, measured):** lookups run in the egui frame loop. Bundles should be built once per language
  at startup or on a language change, not per frame. Measure before and after the first conversion.
- **Planning:** EPIC-087 acceptance criteria are unchanged. Add a `references:` link to this file once it is accepted.

## Open questions for the owner

1. **Number.** `ls docs/decisions` ends at DEC-0050 and no branch uses DEC-0051, so this file takes DEC-0051, not
   DEC-0052 as the research brief first named it. Confirm, or renumber if DEC-0051 is reserved elsewhere.
2. **Format.** Accept Fluent (option 1), or ask for a gettext check on Windows first (option 3)?
3. **Line limit.** Does the 150-line rule apply to `.ftl` catalogue files? The recommendation above says no, with a 300-line cap.
4. **Right-to-left and fonts.** Arabic, Hebrew and Persian need bidi layout and fonts with the right glyphs in egui. Not
   checked here. Is RTL in scope for the first languages?
5. **Who translates and reviews.** Machine translation, a contractor, or community volunteers? This decides whether the
   format must be friendly to non-developers (`.ftl` is readable, `.po` has the wider tool support).
6. **Dev-only text.** Should log lines and debug output stay English-only and outside the catalogue? Proposed: yes.
7. **Unverified.** Windows behaviour of `gettext-sys`; the exact user-facing share of studyfrog-service's text; and whether
   a conversion story list exists in `docs/planning/`.
