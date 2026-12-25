# Draft translation (cs), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (bez názvu)
ui-misc-grade-choice-line = Vaše odpověď získala { $pct } % ({ $rule }). Doporučené hodnocení: { $rating }.
ui-misc-console-script-text-a11y = Text skriptu
ui-misc-console-error-end = na konci
ui-misc-console-error-line = řádek { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  chyba: { $text }
ui-misc-console-line-event = { $time }s  událost { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Uložen { $n } prompt do { $folder }.
   *[other] Uloženo { $n } promptů do { $folder }.
}
ui-misc-prompts-not-text = { $name } není textový soubor. U PDF nejprve zkopírujte text do souboru .txt.
ui-misc-prompts-file-empty = { $name } je prázdný.
ui-misc-run-progress-base = { $done } hotovo · { $open } zbývá
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 opakování)
   *[other] { $base } ({ $n } opakování)
}
ui-misc-clock-one-min = Zbývá jedna minuta
ui-misc-clock-ten-sec = Zbývá deset sekund
ui-misc-clock-time-used = Využitý čas { $time }
ui-misc-run-time-line = { $pacing }, využito { $used }
ui-misc-run-time-line-rate = { $pacing }, využito { $used }, { $rate } odpovědí za minutu
ui-misc-contrast-range-error = Vyberte { $lo } až { $hi } položek pro srovnávací cvičení.
ui-misc-contrast-saved = Rozdíl uložen v { $targets }.
ui-misc-focus-break-over = Přestávka skončila.
ui-misc-focus-recorded = Blok soustředění { $minutes } min zaznamenán; dnes { $today } min.
ui-misc-focus-recorded-towards = Blok soustředění { $minutes } min zaznamenán pro „{ $title }“; dnes { $today } min.
ui-misc-focus-record-failed = Blok soustředění se nepodařilo zaznamenat: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Blok soustředění na { $n } minutu.
   *[other] Blok soustředění na { $n } minut.
}
ui-misc-tutorial-step-1-title = Vytvořte balíček
ui-misc-tutorial-step-1-text = Balíček drží to, co se učíte k jednomu předmětu. Stiskněte "+ Vytvořit" v horní liště, vyberte Balíček jako typ, pojmenujte jej a vytvořte.
ui-misc-tutorial-step-2-title = Vytvořte kartičku
ui-misc-tutorial-step-2-text = Znovu stiskněte "+ Vytvořit", ponechte Kartička jako typ, vyberte svůj balíček jako nadřazený a napište otázku na přední stranu a odpověď na zadní.
ui-misc-tutorial-step-3-title = Procvičte ji
ui-misc-tutorial-step-3-text = Vyberte svůj balíček, spusťte procvičování, stiskněte Mezerník pro zobrazení odpovědi a ohodnoťte čísly 1 až 4, jak dobře jste ji uměli.
ui-misc-tutorial-step-4-title = Naplánujte sezení
ui-misc-tutorial-step-4-text = Vyberte den v kalendáři a přidejte studijní sezení pro svůj balíček, aby vám to StudyFrog připomněl.
ui-misc-run-compare-failed = Vaši odpověď se nepodařilo porovnat: { $error }
ui-misc-run-exam-compare-failed = Odpověď se nepodařilo porovnat; počítá se za 0: { $error }
ui-misc-run-rerate-failed = Hodnocení se nepodařilo změnit: { $error }
ui-misc-run-format-fit-failed = Porovnání formátů se nepodařilo načíst: { $error }
ui-misc-run-save-step-failed = Váš postup se nepodařilo uložit: { $error }
ui-misc-run-start-failed = Běh se nepodařilo spustit: { $error }
ui-misc-run-load-item-failed = Položku se nepodařilo načíst: { $error }
ui-misc-run-item-unloaded = (tuto položku se nepodařilo načíst: { $error })
ui-misc-search-failed = Hledání selhalo: { $error }
ui-misc-console-exported = Protokol konzole byl zapsán do { $path }.
ui-misc-console-export-failed = Protokol konzole se nepodařilo zapsat: { $error }
ui-misc-jobs-load-failed = Úlohy se nepodařilo přečíst: { $error }
ui-misc-jobs-saved = Uloženo. Nová nastavení platí od příštího spuštění.
ui-misc-jobs-need-name-script = Nová úloha potřebuje název a skript.
ui-misc-jobs-duplicate = Úloha s názvem { $name } již existuje.
ui-misc-jobs-added = Přidáno. Nastavte její rozvrh nebo události a poté uložte.
ui-misc-help-need-vault = Nejprve otevřete trezor: vaše vlastní stránky nápovědy jsou v něm uloženy.
ui-misc-help-default-page-name = Moje stránka
ui-misc-help-fallback-title = Stránka
ui-misc-help-copy-name = { $title } (moje kopie)
ui-misc-help-saved = Uloženo "{ $name }".
ui-misc-help-deleted = Stránka byla smazána.
ui-misc-help-delete-failed = Stránku se nepodařilo smazat: { $error }
ui-misc-help-unknown-link = Žádná stránka nápovědy se nejmenuje "{ $target }".
ui-misc-help-load-failed = Vaše stránky nápovědy se nepodařilo přečíst: { $error }
ui-misc-poll-failed = Kontrola trezoru selhala: { $error }
ui-misc-studio-opened = Otevřeno { $path }
ui-misc-studio-open-failed = Nepodařilo se otevřít { $path }: { $error }
ui-misc-studio-saved = Skript uložen do { $path }
ui-misc-studio-save-failed = Nepodařilo se uložit skript: { $error }
ui-misc-studio-result = Výsledek: { $value }
ui-misc-studio-error = Chyba skriptu: { $error }
ui-misc-jobs-reading = Načítání úloh…
ui-misc-console-cut = … (zkráceno)
ui-misc-console-script-finished = dokončen
ui-misc-console-script-timeout = překročil časový limit
ui-misc-console-script-failed = selhal (ukončovací kód { $code })
ui-misc-console-script-line = skript { $job } { $how }
ui-misc-choice-no-item = dorazila zpráva volby bez položky volby
ui-misc-choice-already-answered = volba již byla zodpovězena
ui-misc-choice-bad-options = zvolené možnosti neodpovídají položce
ui-misc-choice-bad-option-num = možnost { $number } není na kartičce
ui-misc-choice-nothing-chosen = požadováno odeslání bez jakéhokoli výběru
ui-misc-nav-need-vault = obrazovka { $screen } vyžaduje otevřený trezor
ui-misc-console-script-started = spuštěn { $job }; jeho výstup se zobrazí po dokončení
ui-misc-jobs-access-read = čtení
ui-misc-jobs-access-write = zápis
ui-misc-jobs-access-destructive = destruktivní
ui-misc-canvas-badge-card = KARTIČKA
ui-misc-canvas-badge-note = POZNÁMKA
ui-misc-canvas-badge-text = TEXT
