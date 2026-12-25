# Draft translation (nb), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (uten tittel)
ui-misc-grade-choice-line = Svaret ditt fikk { $pct } % ({ $rule }). Foreslått vurdering: { $rating }.
ui-misc-console-script-text-a11y = Skripttekst
ui-misc-console-error-end = på slutten
ui-misc-console-error-line = linje { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  feil: { $text }
ui-misc-console-line-event = { $time }s  hendelse { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Lagret { $n } ledetekst til { $folder }.
   *[other] Lagret { $n } ledetekster til { $folder }.
}
ui-misc-prompts-not-text = { $name } er ikke en tekstfil. For en PDF kopierer du teksten inn i en .txt-fil først.
ui-misc-prompts-file-empty = { $name } er tom.
ui-misc-run-progress-base = { $done } gjort · { $open } igjen
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 gjentakelse)
   *[other] { $base } ({ $n } gjentakelser)
}
ui-misc-clock-one-min = Ett minutt igjen
ui-misc-clock-ten-sec = Ti sekunder igjen
ui-misc-clock-time-used = Brukt tid { $time }
ui-misc-run-time-line = { $pacing }, brukt { $used }
ui-misc-run-time-line-rate = { $pacing }, brukt { $used }, { $rate } svar i minuttet
ui-misc-contrast-range-error = Velg { $lo } til { $hi } elementer for en kontrastøvelse.
ui-misc-contrast-saved = Lagret skillet i { $targets }.
ui-misc-focus-break-over = Pausen er over.
ui-misc-focus-recorded = Fokusøkt på { $minutes } min registrert; { $today } min i dag.
ui-misc-focus-recorded-towards = Fokusøkt på { $minutes } min registrert mot "{ $title }"; { $today } min i dag.
ui-misc-focus-record-failed = Kunne ikke registrere fokusøkten: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Fokusøkt på { $n } minutt.
   *[other] Fokusøkt på { $n } minutter.
}
ui-misc-tutorial-step-1-title = Opprett en bunke
ui-misc-tutorial-step-1-text = En bunke inneholder det du lærer for ett fag. Trykk på "+ Opprett" i topplinjen, velg Bunke som type, gi den et navn og opprett den.
ui-misc-tutorial-step-2-title = Opprett et kort
ui-misc-tutorial-step-2-text = Trykk på "+ Opprett" igjen, behold Kort som type, velg bunken din som overordnet, og skriv et spørsmål på forsiden og svaret på baksiden.
ui-misc-tutorial-step-3-title = Øv på det
ui-misc-tutorial-step-3-text = Velg bunken din, start øvingen, trykk på Mellomrom for å se svaret og vurder fra 1 til 4 hvor godt du kunne det.
ui-misc-tutorial-step-4-title = Planlegg en økt
ui-misc-tutorial-step-4-text = Velg en dag i kalenderen og legg til en studieøkt for bunken din, slik at StudyFrog minner deg på den.
ui-misc-run-compare-failed = Kunne ikke sammenligne svaret ditt: { $error }
ui-misc-run-exam-compare-failed = Kunne ikke sammenligne et svar; det teller 0: { $error }
ui-misc-run-rerate-failed = Kunne ikke endre vurderingen: { $error }
ui-misc-run-format-fit-failed = Kunne ikke lese formatsammenligningen: { $error }
ui-misc-run-save-step-failed = Kunne ikke lagre fremgangen din: { $error }
ui-misc-run-start-failed = Kunne ikke starte økten: { $error }
ui-misc-run-load-item-failed = Kunne ikke laste et element: { $error }
ui-misc-run-item-unloaded = (dette elementet kunne ikke lastes: { $error })
ui-misc-search-failed = Søk mislyktes: { $error }
ui-misc-console-exported = Konsolloggen ble skrevet til { $path }.
ui-misc-console-export-failed = Kunne ikke skrive konsolloggen: { $error }
ui-misc-jobs-load-failed = Kunne ikke lese jobbene: { $error }
ui-misc-jobs-saved = Lagret. De nye innstillingene gjelder fra neste kjøring.
ui-misc-jobs-need-name-script = En ny jobb trenger et navn og et skript.
ui-misc-jobs-duplicate = Det finnes allerede en jobb som heter { $name }.
ui-misc-jobs-added = Lagt til. Angi tidsplan eller hendelser, og lagre deretter.
ui-misc-help-need-vault = Åpne et hvelv først: dine egne hjelpesider lagres i det.
ui-misc-help-default-page-name = Min side
ui-misc-help-fallback-title = Side
ui-misc-help-copy-name = { $title } (min kopi)
ui-misc-help-saved = Lagret "{ $name }".
ui-misc-help-deleted = Siden ble slettet.
ui-misc-help-delete-failed = Siden kunne ikke slettes: { $error }
ui-misc-help-unknown-link = Ingen hjelpeside heter "{ $target }".
ui-misc-help-load-failed = Hjelpesidene dine kunne ikke leses: { $error }
ui-misc-poll-failed = Kontroll av hvelvet mislyktes: { $error }
ui-misc-studio-opened = Åpnet { $path }
ui-misc-studio-open-failed = Kunne ikke åpne { $path }: { $error }
ui-misc-studio-saved = Skript lagret til { $path }
ui-misc-studio-save-failed = Kunne ikke lagre skript: { $error }
ui-misc-studio-result = Resultat: { $value }
ui-misc-studio-error = Skriptfeil: { $error }
ui-misc-jobs-reading = Leser jobbene…
ui-misc-console-cut = … (kuttet)
ui-misc-console-script-finished = fullført
ui-misc-console-script-timeout = overskred tidsavbruddet
ui-misc-console-script-failed = feilet (avslutningskode { $code })
ui-misc-console-script-line = skript { $job } { $how }
ui-misc-choice-no-item = en valgmelding ankom uten noe valgelement
ui-misc-choice-already-answered = valget er allerede besvart
ui-misc-choice-bad-options = de valgte alternativene passer ikke til elementet
ui-misc-choice-bad-option-num = alternativ { $number } finnes ikke på kortet
ui-misc-choice-nothing-chosen = innsending forespurt uten noe valgt
ui-misc-nav-need-vault = skjermen { $screen } trenger et åpent hvelv
ui-misc-console-script-started = startet { $job }; utdata følger når det er ferdig
ui-misc-jobs-access-read = lesing
ui-misc-jobs-access-write = skriving
ui-misc-jobs-access-destructive = destruktiv
ui-misc-canvas-badge-card = KORT
ui-misc-canvas-badge-note = NOTAT
ui-misc-canvas-badge-text = TEKST
