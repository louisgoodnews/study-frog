# Draft translation (da), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (uden titel)
ui-misc-grade-choice-line = Dit svar opnåede { $pct } % ({ $rule }). Foreslået vurdering: { $rating }.
ui-misc-console-script-text-a11y = Scripttekst
ui-misc-console-error-end = til sidst
ui-misc-console-error-line = linje { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  fejl: { $text }
ui-misc-console-line-event = { $time }s  hændelse { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Gemte { $n } prompt til { $folder }.
   *[other] Gemte { $n } prompts til { $folder }.
}
ui-misc-prompts-not-text = { $name } er ikke en tekstfil. For en PDF skal du kopiere teksten ind i en .txt-fil først.
ui-misc-prompts-file-empty = { $name } er tom.
ui-misc-run-progress-base = { $done } klaret · { $open } tilbage
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 gentagelse)
   *[other] { $base } ({ $n } gentagelser)
}
ui-misc-clock-one-min = Ét minut tilbage
ui-misc-clock-ten-sec = Ti sekunder tilbage
ui-misc-clock-time-used = Brugt tid { $time }
ui-misc-run-time-line = { $pacing }, brugt { $used }
ui-misc-run-time-line-rate = { $pacing }, brugt { $used }, { $rate } svar i minuttet
ui-misc-contrast-range-error = Vælg { $lo } til { $hi } elementer til en kontrastøvelse.
ui-misc-contrast-saved = Gemte skelnen i { $targets }.
ui-misc-focus-break-over = Pausen er slut.
ui-misc-focus-recorded = Fokusblok på { $minutes } min registreret; { $today } min i dag.
ui-misc-focus-recorded-towards = Fokusblok på { $minutes } min registreret til "{ $title }"; { $today } min i dag.
ui-misc-focus-record-failed = Kunne ikke registrere fokusblokken: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Fokussession på { $n } minut.
   *[other] Fokussession på { $n } minutter.
}
ui-misc-tutorial-step-1-title = Opret en stak
ui-misc-tutorial-step-1-text = En stak rummer det, du lærer i ét fag. Tryk på "+ Opret" i topbjælken, vælg Stak som type, giv den et navn, og opret den.
ui-misc-tutorial-step-2-title = Opret et kort
ui-misc-tutorial-step-2-text = Tryk på "+ Opret" igen, behold Kort som type, vælg din stak som overordnet, og skriv et spørgsmål på forsiden og svaret på bagsiden.
ui-misc-tutorial-step-3-title = Øv det
ui-misc-tutorial-step-3-text = Vælg din stak, start øvelsen, tryk på Mellemrum for at se svaret, og bedøm fra 1 til 4, hvor godt du kunne det.
ui-misc-tutorial-step-4-title = Planlæg en session
ui-misc-tutorial-step-4-text = Vælg en dag i kalenderen, og tilføj en studiesession for din stak, så StudyFrog minder dig om det.
ui-misc-run-compare-failed = Kunne ikke sammenligne dit svar: { $error }
ui-misc-run-exam-compare-failed = Kunne ikke sammenligne et svar; det tæller 0: { $error }
ui-misc-run-rerate-failed = Kunne ikke ændre bedømmelsen: { $error }
ui-misc-run-format-fit-failed = Kunne ikke læse formatsammenligningen: { $error }
ui-misc-run-save-step-failed = Kunne ikke gemme din fremgang: { $error }
ui-misc-run-start-failed = Kunne ikke starte kørslen: { $error }
ui-misc-run-load-item-failed = Kunne ikke indlæse et element: { $error }
ui-misc-run-item-unloaded = (dette element kunne ikke indlæses: { $error })
ui-misc-search-failed = Søgning mislykkedes: { $error }
ui-misc-console-exported = Konsolloggen blev skrevet til { $path }.
ui-misc-console-export-failed = Kunne ikke skrive konsolloggen: { $error }
ui-misc-jobs-load-failed = Kunne ikke læse jobbene: { $error }
ui-misc-jobs-saved = Gemt. De nye indstillinger gælder fra næste kørsel.
ui-misc-jobs-need-name-script = Et nyt job kræver et navn og et script.
ui-misc-jobs-duplicate = Der findes allerede et job med navnet { $name }.
ui-misc-jobs-added = Tilføjet. Angiv tidsplan eller hændelser, og gem derefter.
ui-misc-help-need-vault = Åbn en boks først: dine egne hjælpesider gemmes i den.
ui-misc-help-default-page-name = Min side
ui-misc-help-fallback-title = Side
ui-misc-help-copy-name = { $title } (min kopi)
ui-misc-help-saved = Gemte "{ $name }".
ui-misc-help-deleted = Siden blev slettet.
ui-misc-help-delete-failed = Siden kunne ikke slettes: { $error }
ui-misc-help-unknown-link = Ingen hjælpeside hedder "{ $target }".
ui-misc-help-load-failed = Dine hjælpesider kunne ikke læses: { $error }
ui-misc-poll-failed = Kontrol af boksen mislykkedes: { $error }
ui-misc-studio-opened = Åbnede { $path }
ui-misc-studio-open-failed = Kunne ikke åbne { $path }: { $error }
ui-misc-studio-saved = Script gemt i { $path }
ui-misc-studio-save-failed = Kunne ikke gemme script: { $error }
ui-misc-studio-result = Resultat: { $value }
ui-misc-studio-error = Scriptfejl: { $error }
ui-misc-jobs-reading = Læser jobbene…
ui-misc-console-cut = … (afkortet)
ui-misc-console-script-finished = afsluttet
ui-misc-console-script-timeout = overskred sin tidsgrænse
ui-misc-console-script-failed = mislykkedes (afslutningskode { $code })
ui-misc-console-script-line = script { $job } { $how }
ui-misc-choice-no-item = en valgbesked ankom uden et valgelement
ui-misc-choice-already-answered = valget er allerede besvaret
ui-misc-choice-bad-options = de valgte muligheder passer ikke til elementet
ui-misc-choice-bad-option-num = mulighed { $number } er ikke på kortet
ui-misc-choice-nothing-chosen = indsendelse anmodet uden noget valgt
ui-misc-nav-need-vault = skærmen { $screen } kræver en åben boks
ui-misc-console-script-started = startede { $job }; dets output følger, når det slutter
ui-misc-jobs-access-read = læsning
ui-misc-jobs-access-write = skrivning
ui-misc-jobs-access-destructive = destruktiv
ui-misc-canvas-badge-card = KORT
ui-misc-canvas-badge-note = NOTE
ui-misc-canvas-badge-text = TEKST
