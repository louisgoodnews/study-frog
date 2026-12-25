# Draft translation (sk), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (bez názvu)
ui-misc-grade-choice-line = Vaša odpoveď získala { $pct } % ({ $rule }). Navrhované hodnotenie: { $rating }.
ui-misc-console-script-text-a11y = Text skriptu
ui-misc-console-error-end = na konci
ui-misc-console-error-line = riadok { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  chyba: { $text }
ui-misc-console-line-event = { $time }s  udalosť { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Uložený { $n } prompt do { $folder }.
   *[other] Uložených { $n } promptov do { $folder }.
}
ui-misc-prompts-not-text = { $name } nie je textový súbor. Pri PDF najprv skopírujte text do súboru .txt.
ui-misc-prompts-file-empty = { $name } je prázdny.
ui-misc-run-progress-base = { $done } hotovo · { $open } zostáva
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 opakovanie)
   *[other] { $base } ({ $n } opakovaní)
}
ui-misc-clock-one-min = Zostáva jedna minúta
ui-misc-clock-ten-sec = Zostáva desať sekúnd
ui-misc-clock-time-used = Využitý čas { $time }
ui-misc-run-time-line = { $pacing }, využité { $used }
ui-misc-run-time-line-rate = { $pacing }, využité { $used }, { $rate } odpovedí za minútu
ui-misc-contrast-range-error = Vyberte { $lo } až { $hi } položiek pre porovnávacie cvičenie.
ui-misc-contrast-saved = Rozdiel uložený v { $targets }.
ui-misc-focus-break-over = Prestávka sa skončila.
ui-misc-focus-recorded = Blok sústredenia { $minutes } min zaznamenaný; dnes { $today } min.
ui-misc-focus-recorded-towards = Blok sústredenia { $minutes } min zaznamenaný pre „{ $title }“; dnes { $today } min.
ui-misc-focus-record-failed = Blok sústredenia sa nepodarilo zaznamenať: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Relácia sústredenia na { $n } minútu.
   *[other] Relácia sústredenia na { $n } minút.
}
ui-misc-tutorial-step-1-title = Vytvorte balík
ui-misc-tutorial-step-1-text = Balík drží to, čo sa učíte k jednému predmetu. Stlačte "+ Vytvoriť" v hornej lište, vyberte Balík ako typ, pomenujte ho a vytvorte.
ui-misc-tutorial-step-2-title = Vytvorte kartičku
ui-misc-tutorial-step-2-text = Znova stlačte "+ Vytvoriť", ponechajte Kartička ako typ, vyberte svoj balík ako nadradený a napíšte otázku na prednú stranu a odpoveď na zadnú.
ui-misc-tutorial-step-3-title = Precvičte ju
ui-misc-tutorial-step-3-text = Vyberte svoj balík, spustite precvičovanie, stlačte Medzerník na zobrazenie odpovede a ohodnoťte číslami 1 až 4, ako dobre ste ju vedeli.
ui-misc-tutorial-step-4-title = Naplánujte reláciu
ui-misc-tutorial-step-4-text = Vyberte deň v kalendári a pridajte študijnú reláciu pre svoj balík, aby vám to StudyFrog pripomenul.
ui-misc-run-compare-failed = Vašu odpoveď sa nepodarilo porovnať: { $error }
ui-misc-run-exam-compare-failed = Odpoveď sa nepodarilo porovnať; počíta sa za 0: { $error }
ui-misc-run-rerate-failed = Hodnotenie sa nepodarilo zmeniť: { $error }
ui-misc-run-format-fit-failed = Porovnanie formátov sa nepodarilo načítať: { $error }
ui-misc-run-save-step-failed = Váš postup sa nepodarilo uložiť: { $error }
ui-misc-run-start-failed = Beh sa nepodarilo spustiť: { $error }
ui-misc-run-load-item-failed = Položku sa nepodarilo načítať: { $error }
ui-misc-run-item-unloaded = (túto položku sa nepodarilo načítať: { $error })
ui-misc-search-failed = Hľadanie zlyhalo: { $error }
ui-misc-console-exported = Protokol konzoly bol zapísaný do { $path }.
ui-misc-console-export-failed = Protokol konzoly sa nepodarilo zapísať: { $error }
ui-misc-jobs-load-failed = Úlohy sa nepodarilo prečítať: { $error }
ui-misc-jobs-saved = Uložené. Nové nastavenia platia od budúceho spustenia.
ui-misc-jobs-need-name-script = Nová úloha potrebuje názov a skript.
ui-misc-jobs-duplicate = Úloha s názvom { $name } už existuje.
ui-misc-jobs-added = Pridané. Nastavte jej rozvrh alebo udalosti a potom uložte.
ui-misc-help-need-vault = Najprv otvorte trezor: vaše vlastné stránky pomocníka sú v ňom uložené.
ui-misc-help-default-page-name = Moja stránka
ui-misc-help-fallback-title = Stránka
ui-misc-help-copy-name = { $title } (moja kópia)
ui-misc-help-saved = Uložené "{ $name }".
ui-misc-help-deleted = Stránka bola odstránená.
ui-misc-help-delete-failed = Stránku sa nepodarilo odstrániť: { $error }
ui-misc-help-unknown-link = Žiadna stránka pomocníka sa nevolá "{ $target }".
ui-misc-help-load-failed = Vaše stránky pomocníka sa nepodarilo prečítať: { $error }
ui-misc-poll-failed = Kontrola trezora zlyhala: { $error }
ui-misc-studio-opened = Otvorené { $path }
ui-misc-studio-open-failed = Nepodarilo sa otvoriť { $path }: { $error }
ui-misc-studio-saved = Skript uložený do { $path }
ui-misc-studio-save-failed = Nepodarilo sa uložiť skript: { $error }
ui-misc-studio-result = Výsledok: { $value }
ui-misc-studio-error = Chyba skriptu: { $error }
ui-misc-jobs-reading = Čítanie úloh…
ui-misc-console-cut = … (skrátené)
ui-misc-console-script-finished = dokončený
ui-misc-console-script-timeout = prekročil časový limit
ui-misc-console-script-failed = zlyhal (návratový kód { $code })
ui-misc-console-script-line = skript { $job } { $how }
ui-misc-choice-no-item = dorazila správa voľby bez položky voľby
ui-misc-choice-already-answered = voľba už bola zodpovedaná
ui-misc-choice-bad-options = zvolené možnosti sa nehodia k položke
ui-misc-choice-bad-option-num = možnosť { $number } nie je na kartičke
ui-misc-choice-nothing-chosen = požadované odoslanie bez výberu
ui-misc-nav-need-vault = obrazovka { $screen } vyžaduje otvorený trezor
ui-misc-console-script-started = spustený { $job }; výstup sa zobrazí po dokončení
ui-misc-jobs-access-read = čítanie
ui-misc-jobs-access-write = zápis
ui-misc-jobs-access-destructive = deštruktívny
ui-misc-canvas-badge-card = KARTIČKA
ui-misc-canvas-badge-note = POZNÁMKA
ui-misc-canvas-badge-text = TEXT
