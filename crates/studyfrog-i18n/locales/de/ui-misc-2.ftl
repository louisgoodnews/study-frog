# Draft translation (de), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (ohne Titel)
ui-misc-grade-choice-line = Deine Antwort erreichte { $pct } % ({ $rule }). Vorgeschlagene Bewertung: { $rating }.
ui-misc-console-script-text-a11y = Skripttext
ui-misc-console-error-end = am Ende
ui-misc-console-error-line = Zeile { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time } s  { $text }
ui-misc-console-line-command = { $time } s  › { $text }
ui-misc-console-line-error = { $time } s  Fehler: { $text }
ui-misc-console-line-event = { $time } s  Ereignis { $text }
ui-misc-console-line-script = { $time } s  + { $text }
ui-misc-console-line-stdout = { $time } s  stdout: { $text }
ui-misc-console-line-stderr = { $time } s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] { $n } Prompt nach { $folder } gespeichert.
   *[other] { $n } Prompts nach { $folder } gespeichert.
}
ui-misc-prompts-not-text = { $name } ist keine Textdatei. Kopiere bei einem PDF den Text zuerst in eine .txt-Datei.
ui-misc-prompts-file-empty = { $name } ist leer.
ui-misc-run-progress-base = { $done } erledigt · { $open } offen
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 Wiederholung)
   *[other] { $base } ({ $n } Wiederholungen)
}
ui-misc-clock-one-min = Noch eine Minute
ui-misc-clock-ten-sec = Noch zehn Sekunden
ui-misc-clock-time-used = Benötigte Zeit { $time }
ui-misc-run-time-line = { $pacing }, benötigt { $used }
ui-misc-run-time-line-rate = { $pacing }, benötigt { $used }, { $rate } Antworten pro Minute
ui-misc-contrast-range-error = Wähle { $lo } bis { $hi } Einträge für eine Kontrastübung.
ui-misc-contrast-saved = Unterscheidung in { $targets } gespeichert.
ui-misc-focus-break-over = Die Pause ist vorbei.
ui-misc-focus-recorded = Fokusblock von { $minutes } Min. erfasst; heute { $today } Min.
ui-misc-focus-recorded-towards = Fokusblock von { $minutes } Min. für „{ $title }“ erfasst; heute { $today } Min.
ui-misc-focus-record-failed = Fokusblock konnte nicht erfasst werden: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Fokussitzung von { $n } Minute.
   *[other] Fokussitzung von { $n } Minuten.
}
ui-misc-tutorial-step-1-title = Einen Stapel erstellen
ui-misc-tutorial-step-1-text = Ein Stapel enthält, was du für ein Fach lernst. Drücke in der oberen Leiste auf „+ Erstellen“, wähle Stapel als Typ, vergib einen Namen und erstelle ihn.
ui-misc-tutorial-step-2-title = Eine Karte erstellen
ui-misc-tutorial-step-2-text = Drücke erneut auf „+ Erstellen“, belasse Karte als Typ, wähle deinen Stapel als übergeordnet und schreibe eine Frage auf die Vorderseite und die Antwort auf die Rückseite.
ui-misc-tutorial-step-3-title = Üben
ui-misc-tutorial-step-3-text = Wähle deinen Stapel, starte die Übung, drücke die Leertaste, um die Antwort zu sehen, und bewerte mit 1 bis 4, wie gut du sie wusstest.
ui-misc-tutorial-step-4-title = Eine Sitzung planen
ui-misc-tutorial-step-4-text = Wähle einen Tag im Kalender und füge eine Lernsitzung für deinen Stapel hinzu, damit StudyFrog dich erinnert.
ui-misc-run-compare-failed = Deine Antwort konnte nicht verglichen werden: { $error }
ui-misc-run-exam-compare-failed = Eine Antwort konnte nicht verglichen werden; sie zählt 0: { $error }
ui-misc-run-rerate-failed = Die Bewertung konnte nicht geändert werden: { $error }
ui-misc-run-format-fit-failed = Der Formatvergleich konnte nicht gelesen werden: { $error }
ui-misc-run-save-step-failed = Dein Fortschritt konnte nicht gespeichert werden: { $error }
ui-misc-run-start-failed = Durchlauf konnte nicht gestartet werden: { $error }
ui-misc-run-load-item-failed = Ein Eintrag konnte nicht geladen werden: { $error }
ui-misc-run-item-unloaded = (dieser Eintrag konnte nicht geladen werden: { $error })
ui-misc-search-failed = Suche fehlgeschlagen: { $error }
ui-misc-console-exported = Das Konsolenprotokoll wurde nach { $path } geschrieben.
ui-misc-console-export-failed = Konsolenprotokoll konnte nicht geschrieben werden: { $error }
ui-misc-jobs-load-failed = Aufträge konnten nicht gelesen werden: { $error }
ui-misc-jobs-saved = Gespeichert. Die neuen Einstellungen gelten ab dem nächsten Lauf.
ui-misc-jobs-need-name-script = Ein neuer Auftrag braucht einen Namen und ein Skript.
ui-misc-jobs-duplicate = Ein Auftrag namens { $name } existiert bereits.
ui-misc-jobs-added = Hinzugefügt. Lege Zeitplan oder Ereignisse fest und speichere dann.
ui-misc-help-need-vault = Öffne zuerst einen Tresor: deine eigenen Hilfeseiten werden darin gespeichert.
ui-misc-help-default-page-name = Meine Seite
ui-misc-help-fallback-title = Seite
ui-misc-help-copy-name = { $title } (meine Kopie)
ui-misc-help-saved = „{ $name }“ gespeichert.
ui-misc-help-deleted = Die Seite wurde gelöscht.
ui-misc-help-delete-failed = Die Seite konnte nicht gelöscht werden: { $error }
ui-misc-help-unknown-link = Keine Hilfeseite heißt „{ $target }“.
ui-misc-help-load-failed = Deine Hilfeseiten konnten nicht gelesen werden: { $error }
ui-misc-poll-failed = Prüfung des Tresors fehlgeschlagen: { $error }
ui-misc-studio-opened = { $path } geöffnet
ui-misc-studio-open-failed = { $path } konnte nicht geöffnet werden: { $error }
ui-misc-studio-saved = Skript unter { $path } gespeichert
ui-misc-studio-save-failed = Skript konnte nicht gespeichert werden: { $error }
ui-misc-studio-result = Ergebnis: { $value }
ui-misc-studio-error = Skriptfehler: { $error }
ui-misc-jobs-reading = Aufträge werden gelesen…
ui-misc-console-cut = … (gekürzt)
ui-misc-console-script-finished = abgeschlossen
ui-misc-console-script-timeout = hat seine Zeitüberschreitung überschritten
ui-misc-console-script-failed = fehlgeschlagen (Exit-Code { $code })
ui-misc-console-script-line = Skript { $job } { $how }
ui-misc-choice-no-item = eine Auswahlnachricht traf ohne Auswahlelement ein
ui-misc-choice-already-answered = die Auswahl ist bereits beantwortet
ui-misc-choice-bad-options = die gewählten Optionen passen nicht zum Element
ui-misc-choice-bad-option-num = Option { $number } ist nicht auf der Karte
ui-misc-choice-nothing-chosen = Einreichung angefordert, obwohl nichts gewählt wurde
ui-misc-nav-need-vault = der Bildschirm { $screen } benötigt einen geöffneten Tresor
ui-misc-console-script-started = { $job } gestartet; die Ausgabe folgt nach dem Ende
ui-misc-jobs-access-read = lesend
ui-misc-jobs-access-write = schreibend
ui-misc-jobs-access-destructive = destruktiv
ui-misc-canvas-badge-card = KARTE
ui-misc-canvas-badge-note = NOTIZ
ui-misc-canvas-badge-text = TEXT
