---
id: BUG-0077
type: bug
title: "The welcome toast shows English on a localized startup"
status: fixed
resolution: fixed
priority: medium
severity: minor
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0075]
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [ui, i18n, welcome]
created: 2026-12-25
updated: 2026-12-25
---

# BUG-0077: The welcome toast shows English on a localized startup

## Observed behaviour

On Windows 11 (`LODEGO_PROPT-IT`, German OS locale) running the rebuilt release binary (`target\release\studyfrog.exe --screenshot ... --screen home` with a fresh `STUDYFROG_HOME`), the Welcome hero, buttons, and bottom-left status text render in German (`Willkommen bei StudyFrog`, `Tresor öffnen oder erstellen...`, `Aus Sicherung wiederherstellen...`, `Kein Tresor geöffnet`), but the bottom-right toast still shows English:

> Set up your vault
> Choose the folder StudyFrog keeps your notes in.

## Expected behaviour

The toast displays the localized catalogue values from `locales/de/shell.ftl` (`welcome-toast-title` = `Tresor einrichten`, `welcome-toast-detail` = `Wähle den Ordner aus, in dem StudyFrog deine Notizen speichert.`).

## Resolution

Fixed in `crates/studyfrog-ui/src/vault_ui.rs`: moved `state.app = app;` before building the startup settings error notice and called `crate::model::ui_language::sync(&mut state.lang, state.app.language.as_deref());` before `vault_toast(&state.lang)` so the Welcome toast and settings error notice render in the OS/configured locale instead of falling back to English. Verified with `cargo check --offline -j 1 -p studyfrog-ui` (exit `0`).
