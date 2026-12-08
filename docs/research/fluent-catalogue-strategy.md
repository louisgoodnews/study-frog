# Fluent catalogue strategy for StudyFrog

- **Epic:** EPIC-087 (localize StudyFrog into many languages)
- **Proposal:** [DEC-0051](../decisions/DEC-0051-translation-catalogue-format.md) (status proposed)
- **Status:** research, for owner review. No product code changed. No decision accepted.
- **Date:** 2026-12-07

## 1. Question

Which catalogue format and code layout let every user-visible string come from a catalogue, let the 46 languages be
added one story at a time, and keep the egui frame loop fast? The sub-questions: what fluent-bundle 0.16 provides;
whether egui 0.37 can draw the scripts the languages need; where the catalogue lives and how a language is chosen;
which crate owns the lookup; how about 1,350 UI literals and the service and core strings migrate; and what the
lookup costs per frame.

Sources: fluent-bundle 0.16.0 source (with fluent-syntax 0.12.0, unic-langid 0.9.6, intl_pluralrules 7.0.2,
intl-memoizer 0.5.3), read from the Cargo registry after `cargo fetch`; egui, eframe and epaint 0.37.0 and
epaint_default_fonts 0.37.0 source; three probe programs compiled and run in a scratch crate. Claims that were
neither read nor run are marked as such.

## 2. What fluent-bundle 0.16 provides

### 2.1 Building and looking up

- `FluentResource::try_new(String)` parses a resource. On failure it returns the resource and `Vec<ParserError>`
  (`src/resource.rs`). A probe with an unclosed placeable returned one parse error.
- `FluentBundle::new(vec![langid])` plus `add_resource(&res)`. A duplicate id fails with `FluentError::Overriding`
  (`src/errors.rs`, doc example).
- `get_message(id) -> Option<FluentMessage>`, then `msg.value()`, then
  `format_pattern(pattern, Some(&args), &mut errors) -> Cow<str>`. `has_message(id)` tests existence (`src/bundle.rs`).
- Arguments: `FluentArgs::new()` and `args.set("name", value)`. Attributes: `msg.get_attribute(key)` (`src/message.rs`).
- Identifiers (probe-verified): letters, digits, hyphens and underscores, starting with a letter. A leading digit
  (`9x`) and a dot (`home.hero`) are rejected. The convention here is lowercase hyphenated names.

### 2.2 Errors

- Parse errors come from `try_new` as values, so a test can assert on them.
- Resolver errors go into the `errors` vector of `format_pattern`; nothing is returned as `Err`. A missing argument
  leaves the placeholder visible. Probe: `Hello, { $name }!` with no args gives `"Hello, \u{2068}{$name}\u{2069}!"`
  and `ResolverError(Reference(Variable { id: "name" }))`. Without a test on the English catalogue, `{$name}` reaches
  the UI.
- A missing message is `None`. The fallback chain is ours (section 4.3).

### 2.3 Plurals

Selectors (`{ $n -> [one] ... *[other] ... }`) use plural categories from `intl_pluralrules` 7.0.2, whose source
reports `CLDR_VERSION = 37`. A direct probe of `PluralRules::create` returned:

- `ar`: 0=ZERO 1=ONE 2=TWO 3=FEW 5=FEW 11=MANY 21=MANY
- `pl`: 0=MANY 1=ONE 2=FEW 3=FEW 5=MANY 11=MANY 21=MANY
- `ru`: 0=MANY 1=ONE 2=FEW 3=FEW 5=MANY 11=MANY 21=ONE
- `de`: only 1 is ONE. `ja`: always OTHER.

A hand-written `if n == 1` gets Polish, Russian and Arabic wrong. Rule: no plural in Rust (section 7).

### 2.4 Thread safety (decides where the bundle lives)

- The default `FluentBundle<FluentResource>` uses a `RefCell` memoizer and **is not `Send`**. A probe with
  `assert_send::<FluentBundle<FluentResource>>()` failed to compile on `RefCell<TypeMap>`.
- `fluent_bundle::concurrent::FluentBundle<FluentResource>` (a `Mutex` memoizer) compiled as `Send + Sync`.
- So the egui thread can own the default bundle. A worker thread that needs text should use the concurrent bundle, or
  return keys to the UI (section 5.3).

### 2.5 Bidi isolation marks

- `use_isolating` defaults to `true` (`src/bundle.rs`). Each placeable is wrapped in U+2068 and U+2069; the probe
  output is `"Hello, \u{2068}Ahmad\u{2069}!"`. `set_use_isolating(false)` turns this off.
- egui 0.37 drops U+2068 and U+2069 without drawing them: both are in `invisible_char`
  (`epaint/src/text/unicode.rs`). They are harmless today, and must be kept if a bidi pass is added (section 3.2).

### 2.6 Licences

fluent-bundle, fluent-syntax: Apache-2.0 OR MIT. unic-langid: MIT OR Apache-2.0. intl_pluralrules: Apache-2.0/MIT.
The `langid!` macro of unic-langid is behind a feature; the probes used `str::parse::<LanguageIdentifier>()`.
Build-vs-buy (P10): fluent-bundle does the syntax, selectors, CLDR plurals and isolation; we build the loader, key
registry, fallback, language choice and checks. `fluent-templates` 0.15.1 was not read (section 9.5).

## 3. Scripts and fonts (hard constraint)

### 3.1 What egui 0.37 ships

`epaint_default_fonts` 0.37.0 embeds Hack-Regular.ttf (MIT, per `fonts/Hack-Regular.txt`), Ubuntu-Light.ttf (Ubuntu
Font Licence 1.0), and two emoji fonts that carry no text letters (NotoEmoji under OFL 1.1 and emoji-icon-font under
MIT, both behind feature flags). No crate in the workspace installs a font of its own (a grep for `FontDefinitions`,
`insert_font`, `font_data` and `set_fonts` in `crates/` finds nothing).

Coverage, measured by reading each font's `cmap` table in Python (no fontTools on this machine). Both text fonts
give the same result:

| Sample | Ubuntu-Light and Hack |
|---|---|
| Latin-1 (U+00C0 to U+00FF) | 100% |
| Latin Extended-A (ł, ő, ş, ğ, ı) | 100% |
| Greek (α), Cyrillic (ж) | 100% |
| Arabic (ا), Devanagari (क), Thai (ก), CJK ideograph (你) | **0%** |

A character no font has is drawn as the `.notdef` glyph, "tofu" (`epaint/src/text/family.rs`).

### 3.2 Shaping and bidi

- **Shaping: present.** epaint depends on `harfrust` 0.12.0 (HarfBuzz port) and `skrifa` 0.44.0
  (`epaint/src/text/font_face.rs`). Joining and reordering inside one run can work once a font with the glyphs is loaded.
  Not tested in a window in this pass.
- **Bidi reordering: absent.** `text_layout.rs` says script-aware splitting "would need ... once RTL/bidi support is
  added", and `unicode.rs` has `// TODO(emilk): heed bidi characters`. No UAX #9 pass was found. Expected result: a
  right-to-left sentence shows its words in logical order (wrong). TASK-0374 tests this.
- `unicode-bidi` 0.3.18 is already in `Cargo.lock` (through another crate), the candidate for a reorder pass in our
  code before text reaches egui. Build-or-buy is decided in TASK-0374.
- Persian and Urdu share the Arabic script but need extra glyphs (Urdu Nastaliq is not in Noto Sans Arabic).

### 3.3 Font files that would be needed

Recollection of the Noto family, not downloaded here. Sizes are unknown until TASK-0374 measures them.

- Arabic, Persian, Urdu: Noto Sans Arabic (SIL OFL 1.1). Hebrew: Noto Sans Hebrew (OFL 1.1).
- Hindi, Marathi: Noto Sans Devanagari (OFL 1.1). Bengali: Noto Sans Bengali (OFL 1.1). Thai: Noto Sans Thai (OFL 1.1).
- Chinese, Japanese, Korean: Noto Sans CJK, or per-region Noto Sans SC, JP, KR (OFL 1.1). These are very large; a
  subset of the catalogue's characters is the only practical bundling route, and subsetting must be checked against OFL.
- Windows system fonts (Nirmala UI, Leelawadee UI, Microsoft YaHei): normally not redistributable. Reading them at run
  time from the Windows font folder is possible, but the look then depends on the OS. Needs a licence check.

Each bundled font adds its size to the binary (`include_bytes!`) or the app folder, to start-up memory, and to the
glyph atlas. Effects not measured.

### 3.4 Consequence

- Latin and Cyrillic languages (English, German, French, Spanish, Italian, Dutch, Portuguese, Polish, Czech, Turkish,
  Russian and similar) can ship with **no new font**, if their letters are in Ubuntu-Light. Sampled, not checked per language.
- Arabic-script languages, Hebrew, Hindi, Bengali, Thai and CJK need a font. Arabic-script and Hebrew also need the
  bidi pass. None ships until TASK-0374 proves rendering. This is a gate on those stories.

## 4. Catalogue layout and language selection

### 4.1 Files

- One `.ftl` file per language **per area**, not one per language: a translator sees one screen at a time, each file
  stays reviewable, and a missing area falls back cleanly.
- Layout: `assets/locales/en/home.ftl`, `assets/locales/en/wizard.ftl`, and so on, with areas following the view modules.
  Each file under about 300 lines (section 6.4).

### 4.2 Embedded or read at run time

- **Recommended: embed with `include_str!`.** The repo already uses it in 13 places (for example
  `crates/studyfrog-service/src/help_pages.rs`). The binary needs no folder, and a missing file is a build error.
- Cost: a rebuild per translation edit, and one executable holding every language. Binary size with all 46 languages is
  unknown; measure once about 10 languages exist.
- Alternative: read `.ftl` from the app folder at run time. Smaller binary, translators test without a rebuild, but
  it needs a missing-file path and packaging rules (AppImage and Windows packages must copy the folder).

### 4.3 Fallback

- Lookup order: the selected language, then English, then the key itself. `get_message` returns `None` for a missing
  key, so this chain is ours.
- Debug builds show the key in brackets, so missing text is noticed. Release builds show English.
- A key missing in English fails a test (section 7), so the last step should not be reached in release.

### 4.4 Language choice

- Setting: `language` in `app.toml` (the config crate owns `app.toml`, `crates/studyfrog-config/src/app.rs`). Values
  `"auto"` or a tag such as `"de"`. Default `"auto"`.
- `auto` reads the OS locale. Workspace lints forbid `unsafe` (`unsafe_code = "forbid"`), so a Win32 call written by
  us needs an ADR. The buy option is a small crate such as `sys-locale`, which is not in `Cargo.lock` and was not read.
  Chosen in TASK-0371.
- Negotiation: `de-AT` falls back to `de`, then English. `fluent-langneg` 0.13.1 (in the lock through fluent-bundle)
  does this; to be confirmed in TASK-0371.
- The Settings picker lists languages from the catalogue table, so a story adds one file set and one table entry.

## 5. Crate layout and dependency direction

### 5.1 The new crate

- Name: **`studyfrog-i18n`** in `crates/studyfrog-i18n/` (package and library names as the other `studyfrog-*` crates;
  `docs/rules/rust.md` and `scripts/check-deps.sh` use `crates/studyfrog-<name>/`). No existing crate has this name.
- Contents, each file under 150 lines, with `///` docs and a `docs/src/studyfrog_i18n/` page per top-level item:
  `Language` and negotiation; `Catalogue` (one bundle per language, built once); `t(key)` and `t_with(key, args)`;
  the key registry (key, English text, area) used by tests; one `thiserror` enum.
- Dependencies: `fluent-bundle`, `unic-langid`, and `intl_pluralrules` through it. No `studyfrog-*` crate. No egui.
- No inherent `impl` blocks (`docs/rules/studyfrog.md`, `scripts/check-impls.sh`): lookup is free functions.

### 5.2 Dependency direction

`scripts/check-deps.sh` keeps one allowed list per crate. The change is additive:

- `[i18n]=""`: a leaf that depends on no StudyFrog crate, so no cycle is possible;
- add `i18n` to the lists of `ui`, `app`, `service`, `speech`, and `core` if core keeps user text (section 5.3).

`app -> ui -> service -> domain -> core` (ADR 0001, ADR 0006) is unchanged. `studyfrog-config` stores the language
as a string and needs no edge.

### 5.3 Where text is produced

Proposed rule: **services and domain crates return keys and arguments; the UI formats text.** This keeps one bundle on
the UI thread (section 2.4) and keeps egui-free crates free of formatting. Concretely:

- User-facing errors in `core` and `service` (about 79 and 399 heuristic sites in DEC-0051) become typed messages with
  a key and named arguments. The UI maps them to keys. Logs, paths and dev output stay English, outside the catalogue
  (DEC-0051 question 6).
- A worker that must format text uses the concurrent bundle (section 2.4).

The owner should confirm this rule; it is the largest design choice after the format.

## 6. Migration plan

### 6.1 Order, by screen

Users meet the first-run wizard first. Every phase stays testable in English.

- **Phase 0, rails (no visible change):** crate, loader, key table, English fallback, the checks in section 7, and the
  language setting (`auto`, `en`). Gate: checks pass with no key translated (TASK-0370 to TASK-0372).
- **Phase 1, shell and first run:** `view/setup*.rs`, `view/wizard*`, window title and top navigation (TASK-0373).
- **Phase 2, daily screens:** home, library and folders (`view/home*`, `view/library*`, `view/folders/`), the
  rehearsal card and answer buttons (`view/rehearsal*`, `view/run_*`), and the settings screens.
- **Phase 3, editors and less-used screens:** editors (`view/editor.rs`, `view/learn_editor*`, `view/diary/`,
  `view/item_details/`), exams, classroom, board, calendar, PDF (`view/pdf*`), reports (`view/reports*`), games,
  achievements.
- **Phase 4, service, core and the rest:** typed messages of section 5.3 for `core`, `service`, `rehearsal`, `speech`,
  `achieve`, `calendar`, `report`, `app`, `board`, `candle`.

Within a phase: one module per task. Each task's gate is the section 7 checks and the `crates/studyfrog-ui/tests` for
that module.

### 6.2 Finding the remaining hard-coded strings

- `scripts/i18n/check_literals.py` counts literals in UI call positions (`ui.label`, `ui.button`, `RichText::new`,
  `on_hover_text`, `hint_text`, and similar) and `format!` text that reaches egui. It reads source, so it runs in the
  source-check step, not in a test.
- A **ratchet**: the count sits in a baseline file that may only go down, the approach of `scripts/source/baseline.py`
  (DEC-0022). A new hard-coded string fails the gate.
- Counts: DEC-0051 gives about 1,350 sites in 764 files with a broader regex. A simpler regex here
  (`.label|.button|.heading|.on_hover_text` followed by a literal, plus `RichText::new("`) gave about 1,033
  call-site lines in 196 files. The true figure is unknown until TASK-0372 runs the script.

### 6.3 Key names and arguments

- Keys: `<area>-<element>`, for example `home-hero-title`, `rehearsal-answer-show`. Named by role, so an English edit
  does not rename a key.
- Plurals: one key with a selector, never `x-one` and `x-many` chosen in Rust.
- Arguments: named (`{ $count }`), never positional. A test rejects a key whose arguments differ between languages.

### 6.4 The 150-line limit

- `scripts/source/check_source.py` checks `*.rs` only (`rglob("*.rs")`). `.ftl` files are not checked today, so they are
  **not** counted by that check. Recommended: keep it that way, and check `.ftl` at 300 lines in the literal script.
- Migrated `view/*.rs` files keep the 150-line rule. A key call is one line, but a file that grows past 150 lines is
  split in the same task. The DEC-0051 count found 209 of 764 UI files already over 150 lines, which the baseline
  tolerates. Migration must not add lines to those beyond the key calls.

### 6.5 Keeping the screenshot and accessibility tests

- About 158 test files under `crates/studyfrog-ui/tests` query by label or role (a grep for `get_by_label`,
  `query_by_label` or `get_by_role`). They match English text.
- Rule: **the English value is byte-identical to the literal it replaces**, in the same task. Then no test changes.
- The test harness pins English. A test that needs another language passes the language in as a value to
  `Catalogue::new`; `std::env::set_var` is denied by `clippy.toml`.
- `tests/accessibility.rs` audits accessible names. Add a test that every key used on a screen resolves in every
  language, with no `[key]` marker (TASK-0372).
- `scripts/bench-screens.sh` and `scripts/bench-frame-time.sh` need a display and a person; they are not in the default
  gate. The owner decides when a visual check per language is required (section 9.1).

## 7. Quality gates

1. **Key coverage** (`scripts/i18n/check_catalogue.py` and a Rust test): every English key exists in every language,
   and every language key exists in English. A warning during migration; an error when stories close.
2. **Parse errors fail the test:** a test loads every `.ftl` file with `try_new` and fails on any error. A `build.rs`
   parser is possible but adds a build rule; the test is enough.
3. **Resolver errors fail the test:** each English message is formatted with its declared arguments, and `errors` must
   be empty.
4. **No hand-written plural:** a heuristic rule rejects a count compared to `0` or `1` that chooses between two strings
   in `crates/*/src/**/*.rs`. Its first run is reviewed by hand for false positives.
5. **Literal ratchet** (section 6.2) and **`.ftl` cap of 300 lines** (section 6.4).
6. **Machine-translated text is a draft:** each language file's header names its review status. A story closes only
   when a native speaker's review is recorded (STORY-0274 and STORY-0275 criteria).

## 8. Performance plan

### 8.1 What egui does per frame

egui re-runs the view code on every drawn frame, and each label or button calls the lookup. DEC-0006 sets the frame
budget at 16.6 ms (60 Hz), and budgets are UX thresholds (`docs/guides/BENCHMARKING.md`).

### 8.2 What was measured here (development machine, not the reference machine)

A probe built a bundle of 1,350 simple German messages and ran 600 simulated frames of 450 lookups each (400 plain,
50 with one argument), in a release build:

- 411 us per frame with keys prebuilt outside the loop: about 0.9 us per lookup including `format_pattern`.
- 977 us per frame when each key string was built with `format!` inside the loop.

This is a first-order figure. Plain lookups cost about a microsecond, and per-frame string building is the expensive
part. At 450 lookups it is roughly 2 to 6 percent of 16.6 ms on this machine, so caching is worth building. It does not
show whether the app meets its budget.

### 8.3 Proposed design

- Resolve text once per **language generation**: each screen reads `&str` values from a cache rebuilt when the language
  changes (a counter in `Catalogue`). The hit path is a field read.
- Keys are `&'static str` constants from the key registry, so no `format!` runs per lookup.
- Arguments: profile before optimising; the common case is two or three entries.
- No allocation in the render loop (`docs/rules/studyfrog.md`, P7). The change must show it in the measurement.

### 8.4 Budget question first, then measurements

- **Owner question:** what share of the 16.6 ms frame may text lookup take on the reference machine? Proposal, not a
  measurement: no more than 0.5 ms per frame at the 450-lookup load, and no screen's median frame time moving beyond
  the noise floor in `docs/guides/BENCHMARKING.md`.
- **Micro:** a criterion benchmark in `studyfrog-i18n` for lookup and cache hit at 1, 100 and 450 lookups per frame,
  English and one non-Latin language, on the reference machine (TASK-0370).
- **Macro:** `scripts/bench-frame-time.sh` on the rehearsal card, reports and console before and after the first
  migration (TASK-0373). It needs a display and a person.
- Before and after numbers go in the commit message (`docs/rules/studyfrog.md`, Commits).

## 9. Risks and open decisions

### 9.1 Decisions for the owner

1. **Format.** Accept Fluent via fluent-bundle 0.16 (DEC-0051 option 1). **Recommendation: accept.** The probes confirm
   the API, CLDR plurals and isolation marks.
2. **Service boundary.** Services return typed messages; the UI formats them (section 5.3). **Recommendation: accept.**
   The alternative puts a lock on every lookup and text formatting into egui-free crates.
3. **Scripts and fonts.** Ship Latin and Cyrillic languages first, with no new font. Gate Arabic-script, Hebrew,
   Devanagari, Bengali, Thai and CJK on TASK-0374 (font size, bidi proof, OFL licence). **Recommendation: accept.**
4. **Embedding.** `include_str!`, no folder. **Recommendation: embed**, and measure binary size at about 10 languages;
   the app-folder route stays open.
5. **150-line rule for `.ftl`.** **Recommendation: not applied to catalogue data**, with a 300-line cap in the literal
   script (section 6.4).
6. **Language selection.** `language = "auto"` in `app.toml` with an OS-locale crate (section 4.4). **Recommendation:
   accept**; the crate is confirmed in TASK-0371.
7. **Machine translation.** Drafts only, marked in the file header, with a native-speaker review before a story closes.
   **Recommendation: accept.**
8. **Frame budget.** Confirm the proposed 0.5 ms share (section 8.4), or set another.

### 9.2 The font question

The bundled egui fonts draw only Latin, Greek and Cyrillic. Without a font, Arabic-script languages, Hebrew, Devanagari,
Bengali, Thai, Chinese, Japanese and Korean show tofu, and right-to-left text reads in the wrong word order because egui
0.37 has no bidi pass. Noto fonts (SIL OFL 1.1) are the redistributable route, with a size cost not yet measured and CJK
the largest. Windows system fonts are not redistributable and make rendering depend on the OS. The first release should
therefore ship Latin and Cyrillic languages. The other scripts wait for TASK-0374, which measures font size and proves
the bidi pass in a real window.

### 9.3 Other risks

- **Translators.** Each story needs a native-speaker review (STORY-0274 and STORY-0275). A translator editing `.ftl`
  needs a short guide in `docs/guides/`.
- **Text length.** German and Russian run longer than English; buttons and tabs may clip. Each migration task checks the
  longest language it touches.
- **Font size on Windows.** Each font adds to the binary and the atlas. Measured in TASK-0374.
- **Licences.** Noto (OFL), Hack (MIT) and Ubuntu (UFL) allow bundling with their licence files. Windows fonts do not.
  Any machine-translation provider's terms must allow storing output in the repository; none is chosen here.
- **Grammar.** CLDR covers plural categories; case and agreement need per-message selectors that a reviewer must check.
- **Key drift.** An English rename breaks every language; the key check catches it.
- **Scope.** About 1,350 UI sites plus typed service messages: larger than one story, hence the phases.

### 9.4 What would change the plan

- egui gaining bidi and complex-script support narrows the font and bidi gate.
- Measured lookup cost after caching above budget moves screens to pre-resolved text in state.
- A fluent-bundle release that changes the memoizer or its `Send` bound changes section 2.4.

### 9.5 Not verified

- `fluent-templates` 0.15.1 API (not read). `sys-locale` and `fluent-langneg` APIs (not read beyond the lock).
- Noto font sizes and licence files (recollection). Per-language letter coverage (sampled).
- Frame-time and lookup figures on the reference machine (only the development machine was measured).
- The exact UI literal count (DEC-0051 and the simpler regex disagree).
- Whether `unicode-bidi` reorders egui input correctly (not tested; TASK-0374).
