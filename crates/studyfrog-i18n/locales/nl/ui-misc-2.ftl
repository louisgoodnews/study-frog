# Draft translation (nl), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (naamloos)
ui-misc-grade-choice-line = Je antwoord behaalde { $pct } % ({ $rule }). Voorgestelde beoordeling: { $rating }.
ui-misc-console-script-text-a11y = Scripttekst
ui-misc-console-error-end = aan het einde
ui-misc-console-error-line = regel { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  fout: { $text }
ui-misc-console-line-event = { $time }s  gebeurtenis { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] { $n } prompt opgeslagen in { $folder }.
   *[other] { $n } prompts opgeslagen in { $folder }.
}
ui-misc-prompts-not-text = { $name } is geen tekstbestand. Kopieer voor een PDF eerst de tekst naar een .txt-bestand.
ui-misc-prompts-file-empty = { $name } is leeg.
ui-misc-run-progress-base = { $done } klaar · { $open } over
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 herhaling)
   *[other] { $base } ({ $n } herhalingen)
}
ui-misc-clock-one-min = Nog één minuut
ui-misc-clock-ten-sec = Nog tien seconden
ui-misc-clock-time-used = Gebruikte tijd { $time }
ui-misc-run-time-line = { $pacing }, gebruikt { $used }
ui-misc-run-time-line-rate = { $pacing }, gebruikt { $used }, { $rate } antwoorden per minuut
ui-misc-contrast-range-error = Kies { $lo } tot { $hi } items voor een contrastoefening.
ui-misc-contrast-saved = Onderscheid opgeslagen in { $targets }.
ui-misc-focus-break-over = De pauze is voorbij.
ui-misc-focus-recorded = Focusblok van { $minutes } min vastgelegd; { $today } min vandaag.
ui-misc-focus-recorded-towards = Focusblok van { $minutes } min vastgelegd voor "{ $title }"; { $today } min vandaag.
ui-misc-focus-record-failed = Kon het focusblok niet vastleggen: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Focussessie van { $n } minuut.
   *[other] Focussessie van { $n } minuten.
}
ui-misc-tutorial-step-1-title = Maak een stapel
ui-misc-tutorial-step-1-text = Een stapel bevat wat je voor één vak leert. Klik op "+ Maken" in de bovenbalk, kies Stapel als type, geef hem een naam en maak hem aan.
ui-misc-tutorial-step-2-title = Maak een kaart
ui-misc-tutorial-step-2-text = Klik nogmaals op "+ Maken", houd Kaart als type, kies je stapel als bovenliggende map en schrijf een vraag op de voorkant en het antwoord op de achterkant.
ui-misc-tutorial-step-3-title = Oefen hem
ui-misc-tutorial-step-3-text = Kies je stapel, start de oefening, druk op Spatie om het antwoord te zien en beoordeel met 1 tot 4 hoe goed je het wist.
ui-misc-tutorial-step-4-title = Plan een sessie
ui-misc-tutorial-step-4-text = Kies een dag in de kalender en voeg een studiesessie voor je stapel toe, zodat StudyFrog je eraan herinnert.
ui-misc-run-compare-failed = Kon je antwoord niet vergelijken: { $error }
ui-misc-run-exam-compare-failed = Kon een antwoord niet vergelijken; het telt als 0: { $error }
ui-misc-run-rerate-failed = Kon de beoordeling niet wijzigen: { $error }
ui-misc-run-format-fit-failed = Kon de vormvergelijking niet lezen: { $error }
ui-misc-run-save-step-failed = Kon je voortgang niet opslaan: { $error }
ui-misc-run-start-failed = Kon de sessie niet starten: { $error }
ui-misc-run-load-item-failed = Kon een item niet laden: { $error }
ui-misc-run-item-unloaded = (dit item kon niet worden geladen: { $error })
ui-misc-search-failed = Zoeken mislukt: { $error }
ui-misc-console-exported = Het consolelogboek is geschreven naar { $path }.
ui-misc-console-export-failed = Kon het consolelogboek niet schrijven: { $error }
ui-misc-jobs-load-failed = Kon de taken niet lezen: { $error }
ui-misc-jobs-saved = Opgeslagen. De nieuwe instellingen gelden vanaf de volgende uitvoering.
ui-misc-jobs-need-name-script = Een nieuwe taak heeft een naam en een script nodig.
ui-misc-jobs-duplicate = Er bestaat al een taak met de naam { $name }.
ui-misc-jobs-added = Toegevoegd. Stel het schema of de gebeurtenissen in en sla daarna op.
ui-misc-help-need-vault = Open eerst een kluis: je eigen helppagina's worden daarin bewaard.
ui-misc-help-default-page-name = Mijn pagina
ui-misc-help-fallback-title = Pagina
ui-misc-help-copy-name = { $title } (mijn kopie)
ui-misc-help-saved = "{ $name }" opgeslagen.
ui-misc-help-deleted = De pagina is verwijderd.
ui-misc-help-delete-failed = De pagina kon niet worden verwijderd: { $error }
ui-misc-help-unknown-link = Er heet geen helppagina "{ $target }".
ui-misc-help-load-failed = Je helppagina's konden niet worden gelezen: { $error }
ui-misc-poll-failed = Controleren van de kluis mislukt: { $error }
ui-misc-studio-opened = { $path } geopend
ui-misc-studio-open-failed = Openen van { $path } mislukt: { $error }
ui-misc-studio-saved = Script opgeslagen in { $path }
ui-misc-studio-save-failed = Opslaan van script mislukt: { $error }
ui-misc-studio-result = Resultaat: { $value }
ui-misc-studio-error = Scriptfout: { $error }
ui-misc-jobs-reading = Taken lezen…
ui-misc-console-cut = … (afgekapt)
ui-misc-console-script-finished = voltooid
ui-misc-console-script-timeout = heeft zijn tijdslimiet overschreden
ui-misc-console-script-failed = mislukt (exitcode { $code })
ui-misc-console-script-line = script { $job } { $how }
ui-misc-choice-no-item = er kwam een keuzebericht binnen zonder keuze-item
ui-misc-choice-already-answered = de keuze is al beantwoord
ui-misc-choice-bad-options = de gekozen opties passen niet bij het item
ui-misc-choice-bad-option-num = optie { $number } staat niet op de kaart
ui-misc-choice-nothing-chosen = verzenden aangevraagd terwijl er niets is gekozen
ui-misc-nav-need-vault = het scherm { $screen } heeft een geopende kluis nodig
ui-misc-console-script-started = { $job } gestart; de uitvoer volgt na afloop
ui-misc-jobs-access-read = lezen
ui-misc-jobs-access-write = schrijven
ui-misc-jobs-access-destructive = destructief
ui-misc-canvas-badge-card = KAART
ui-misc-canvas-badge-note = NOTITIE
ui-misc-canvas-badge-text = TEKST
