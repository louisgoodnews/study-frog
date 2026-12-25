# Draft translation (sv), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (namnlös)
ui-misc-grade-choice-line = Ditt svar fick { $pct } % ({ $rule }). Föreslagen bedömning: { $rating }.
ui-misc-console-script-text-a11y = Skripttext
ui-misc-console-error-end = i slutet
ui-misc-console-error-line = rad { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  fel: { $text }
ui-misc-console-line-event = { $time }s  händelse { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Sparade { $n } prompt till { $folder }.
   *[other] Sparade { $n } prompter till { $folder }.
}
ui-misc-prompts-not-text = { $name } är inte en textfil. För en PDF, kopiera texten till en .txt-fil först.
ui-misc-prompts-file-empty = { $name } är tom.
ui-misc-run-progress-base = { $done } klara · { $open } kvar
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 upprepning)
   *[other] { $base } ({ $n } upprepningar)
}
ui-misc-clock-one-min = En minut kvar
ui-misc-clock-ten-sec = Tio sekunder kvar
ui-misc-clock-time-used = Använd tid { $time }
ui-misc-run-time-line = { $pacing }, använt { $used }
ui-misc-run-time-line-rate = { $pacing }, använt { $used }, { $rate } svar per minut
ui-misc-contrast-range-error = Välj { $lo } till { $hi } objekt för en kontrastövning.
ui-misc-contrast-saved = Sparade skillnaden i { $targets }.
ui-misc-focus-break-over = Pausen är slut.
ui-misc-focus-recorded = Fokusblock på { $minutes } min registrerat; { $today } min idag.
ui-misc-focus-recorded-towards = Fokusblock på { $minutes } min registrerat för "{ $title }"; { $today } min idag.
ui-misc-focus-record-failed = Kunde inte registrera fokusblocket: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Fokussession på { $n } minut.
   *[other] Fokussession på { $n } minuter.
}
ui-misc-tutorial-step-1-title = Skapa en kortlek
ui-misc-tutorial-step-1-text = En kortlek håller det du lär dig för ett ämne. Tryck på "+ Skapa" i toppfältet, välj Kortlek som typ, ge den ett namn och skapa den.
ui-misc-tutorial-step-2-title = Skapa ett kort
ui-misc-tutorial-step-2-text = Tryck på "+ Skapa" igen, behåll Kort som typ, välj din kortlek som överordnad och skriv en fråga på framsidan och svaret på baksidan.
ui-misc-tutorial-step-3-title = Öva på det
ui-misc-tutorial-step-3-text = Välj din kortlek, starta övningen, tryck på Mellanslag för att se svaret och betygsätt från 1 till 4 hur väl du kunde det.
ui-misc-tutorial-step-4-title = Planera ett pass
ui-misc-tutorial-step-4-text = Välj en dag i kalendern och lägg till ett studiepass för din kortlek så att StudyFrog påminner dig.
ui-misc-run-compare-failed = Kunde inte jämföra ditt svar: { $error }
ui-misc-run-exam-compare-failed = Kunde inte jämföra ett svar; det räknas som 0: { $error }
ui-misc-run-rerate-failed = Kunde inte ändra betyget: { $error }
ui-misc-run-format-fit-failed = Kunde inte läsa formatjämförelsen: { $error }
ui-misc-run-save-step-failed = Kunde inte spara dina framsteg: { $error }
ui-misc-run-start-failed = Kunde inte starta passet: { $error }
ui-misc-run-load-item-failed = Kunde inte läsa in ett objekt: { $error }
ui-misc-run-item-unloaded = (det här objektet kunde inte läsas in: { $error })
ui-misc-search-failed = Sökningen misslyckades: { $error }
ui-misc-console-exported = Konsolloggen skrevs till { $path }.
ui-misc-console-export-failed = Kunde inte skriva konsolloggen: { $error }
ui-misc-jobs-load-failed = Kunde inte läsa jobben: { $error }
ui-misc-jobs-saved = Sparat. De nya inställningarna gäller från nästa körning.
ui-misc-jobs-need-name-script = Ett nytt jobb behöver ett namn och ett skript.
ui-misc-jobs-duplicate = Det finns redan ett jobb som heter { $name }.
ui-misc-jobs-added = Tillagt. Ställ in schema eller händelser och spara sedan.
ui-misc-help-need-vault = Öppna ett valv först: dina egna hjälpsidor sparas där.
ui-misc-help-default-page-name = Min sida
ui-misc-help-fallback-title = Sida
ui-misc-help-copy-name = { $title } (min kopia)
ui-misc-help-saved = Sparade "{ $name }".
ui-misc-help-deleted = Sidan togs bort.
ui-misc-help-delete-failed = Sidan kunde inte tas bort: { $error }
ui-misc-help-unknown-link = Ingen hjälpsida heter "{ $target }".
ui-misc-help-load-failed = Dina hjälpsidor kunde inte läsas: { $error }
ui-misc-poll-failed = Kontroll av valvet misslyckades: { $error }
ui-misc-studio-opened = Öppnade { $path }
ui-misc-studio-open-failed = Misslyckades med att öppna { $path }: { $error }
ui-misc-studio-saved = Skript sparat till { $path }
ui-misc-studio-save-failed = Misslyckades med att spara skript: { $error }
ui-misc-studio-result = Resultat: { $value }
ui-misc-studio-error = Skriptfel: { $error }
ui-misc-jobs-reading = Läser jobben…
ui-misc-console-cut = … (avklippt)
ui-misc-console-script-finished = slutfördes
ui-misc-console-script-timeout = överskred sin tidsgräns
ui-misc-console-script-failed = misslyckades (slutkod { $code })
ui-misc-console-script-line = skript { $job } { $how }
ui-misc-choice-no-item = ett valmeddelande anlände utan valobjekt
ui-misc-choice-already-answered = valet är redan besvarat
ui-misc-choice-bad-options = de valda alternativen passar inte objektet
ui-misc-choice-bad-option-num = alternativ { $number } finns inte på kortet
ui-misc-choice-nothing-chosen = inskickning begärdes utan att något var valt
ui-misc-nav-need-vault = skärmen { $screen } kräver ett öppet valv
ui-misc-console-script-started = startade { $job }; dess utdata följer när det avslutas
ui-misc-jobs-access-read = läsning
ui-misc-jobs-access-write = skrivning
ui-misc-jobs-access-destructive = destruktiv
ui-misc-canvas-badge-card = KORT
ui-misc-canvas-badge-note = ANTECKNING
ui-misc-canvas-badge-text = TEXT
