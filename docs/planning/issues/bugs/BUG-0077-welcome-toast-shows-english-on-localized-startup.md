---
id: BUG-0077
type: bug
title: "The welcome toast shows English on a localized startup"
status: open
resolution: null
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

## Likely cause

`crates/studyfrog-ui/src/vault_ui.rs` constructs the toast title and detail strings once during startup using `label(lang, "welcome-toast-title")` / `label(lang, "welcome-toast-detail")`, likely before the OS locale bundle is loaded into `LangState`.
