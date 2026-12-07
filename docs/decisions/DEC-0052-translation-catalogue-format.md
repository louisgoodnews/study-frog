# DEC-0052: Translation catalogue format: Fluent through fluent-bundle

- **Status:** accepted
- **Date:** 2026-12-07
- **Decided by:** the owner (Louis), in the chat that followed the EPIC-087 research
- **Research:** EPIC-087; the string inventory and crate survey on branch `localization-catalogue-research`; the strategy in `docs/research/fluent-catalogue-strategy.md` on branch `research-fluent-strategy`
- **Items affected:** EPIC-087, STORY-0274 to STORY-0319 (one translation story per language), TASK-0370 to TASK-0374
- **ADR:** none. The lookup layer is a new crate that every text-producing crate depends on; if that dependency graph
  changes the architecture, an ADR follows with TASK-0370.
- **Numbering:** the proposal was filed as DEC-0051 on branch `localization-catalogue-research`. DEC-0051 is also used
  by the standard-crate rename (TASK-0341), so this accepted record takes DEC-0052.

## Question

EPIC-087 requires every user-visible string to come from a translation catalogue, and the catalogue format to be
recorded before the first language story starts. Which format?

## Decision

1. **Format.** Fluent, through `fluent-bundle` 0.16 with `unic-langid` for language tags, plus a thin StudyFrog lookup
   and loader. Messages live in `.ftl` files, one set per language, with English as the source language and English as
   the fallback for any missing key. Licences: `fluent-bundle` is Apache-2.0 OR MIT.
2. **Service boundary.** The core and service crates return typed messages (a key and its arguments). The UI formats
   them. The default bundle is not `Send`, so it stays on the UI thread; a concurrent bundle is available if a worker
   must format text.
3. **Scripts and fonts.** The first languages use Latin and Cyrillic, which the bundled egui fonts cover. Languages that
   need other scripts (Arabic script, Hebrew, Devanagari, Bengali, Thai, CJK) are gated on the font and bidi spike
   (TASK-0374). Right-to-left and font size questions are decided there, not here.
4. **Embedding.** `.ftl` files are compiled into the binary with `include_str!`, so no locale folder is needed at run
   time. The 150-line limit applies to `.rs` files; `.ftl` files get their own 300-line cap, enforced by the literal
   check (TASK-0372).

## Consequences

- Translators write `.ftl` files, not Rust. Each language story still needs a native-speaker review before it is done.
- A language setting `language = "auto"` in `app.toml` chooses the language; the OS locale is read through a crate
  chosen in TASK-0371, not hand-written Win32 code (the workspace forbids `unsafe`).
- Text lookup is per frame in the UI. The owner sets its budget; the research measured a proposal of at most 0.5 ms per
  frame on the development machine, which is not the reference machine and is not a budget yet.
- Option 3 (gettext) and option 4 (hand-written tables) are rejected: gettext needs a C library on Windows, and
  hand-written tables would need plural and case rules for every language.
