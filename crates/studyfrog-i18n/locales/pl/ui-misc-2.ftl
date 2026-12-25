# Draft translation (pl), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (bez tytułu)
ui-misc-grade-choice-line = Twoja odpowiedź uzyskała { $pct } % ({ $rule }). Sugerowana ocena: { $rating }.
ui-misc-console-script-text-a11y = Tekst skryptu
ui-misc-console-error-end = na końcu
ui-misc-console-error-line = wiersz { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  błąd: { $text }
ui-misc-console-line-event = { $time }s  zdarzenie { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Zapisano { $n } prompt do { $folder }.
   *[other] Zapisano { $n } promptów do { $folder }.
}
ui-misc-prompts-not-text = { $name } nie jest plikiem tekstowym. W przypadku PDF najpierw skopiuj tekst do pliku .txt.
ui-misc-prompts-file-empty = { $name } jest pusty.
ui-misc-run-progress-base = { $done } ukończono · { $open } pozostało
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 powtórzenie)
   *[other] { $base } ({ $n } powtórzeń)
}
ui-misc-clock-one-min = Pozostała jedna minuta
ui-misc-clock-ten-sec = Pozostało dziesięć sekund
ui-misc-clock-time-used = Wykorzystany czas { $time }
ui-misc-run-time-line = { $pacing }, wykorzystano { $used }
ui-misc-run-time-line-rate = { $pacing }, wykorzystano { $used }, { $rate } odpowiedzi na minutę
ui-misc-contrast-range-error = Wybierz od { $lo } do { $hi } elementów do ćwiczenia porównawczego.
ui-misc-contrast-saved = Zapisano rozróżnienie w { $targets }.
ui-misc-focus-break-over = Przerwa dobiegła końca.
ui-misc-focus-recorded = Zapisano blok skupienia: { $minutes } min; dzisiaj { $today } min.
ui-misc-focus-recorded-towards = Zapisano blok skupienia { $minutes } min dla „{ $title }”; dzisiaj { $today } min.
ui-misc-focus-record-failed = Nie udało się zapisać bloku skupienia: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sesja skupienia trwająca { $n } minutę.
   *[other] Sesja skupienia trwająca { $n } minut.
}
ui-misc-tutorial-step-1-title = Utwórz talię
ui-misc-tutorial-step-1-text = Talia gromadzi materiał, którego uczysz się z jednego przedmiotu. Naciśnij „+ Utwórz” na górnym pasku, wybierz Talia jako typ, nadaj jej nazwę i utwórz ją.
ui-misc-tutorial-step-2-title = Utwórz fiszkę
ui-misc-tutorial-step-2-text = Naciśnij ponownie „+ Utwórz”, pozostaw Fiszka jako typ, wybierz swoją talię jako element nadrzędny i wpisz pytanie na awersie oraz odpowiedź na rewersie.
ui-misc-tutorial-step-3-title = Powtórz ją
ui-misc-tutorial-step-3-text = Wybierz swoją talię, rozpocznij powtórkę, naciśnij Spację, aby zobaczyć odpowiedź, i oceń od 1 do 4, jak dobrze ją znałeś.
ui-misc-tutorial-step-4-title = Zaplanuj sesję
ui-misc-tutorial-step-4-text = Wybierz dzień w kalendarzu i dodaj sesję nauki dla swojej talii, aby StudyFrog Ci przypomniał.
ui-misc-run-compare-failed = Nie udało się porównać Twojej odpowiedzi: { $error }
ui-misc-run-exam-compare-failed = Nie udało się porównać odpowiedzi; liczy się jako 0: { $error }
ui-misc-run-rerate-failed = Nie udało się zmienić oceny: { $error }
ui-misc-run-format-fit-failed = Nie udało się odczytać porównania formatów: { $error }
ui-misc-run-save-step-failed = Nie udało się zapisać postępów: { $error }
ui-misc-run-start-failed = Nie udało się rozpocząć przebiegu: { $error }
ui-misc-run-load-item-failed = Nie udało się wczytać elementu: { $error }
ui-misc-run-item-unloaded = (tego elementu nie udało się wczytać: { $error })
ui-misc-search-failed = Wyszukiwanie nie powiodło się: { $error }
ui-misc-console-exported = Dziennik konsoli zapisano do { $path }.
ui-misc-console-export-failed = Nie udało się zapisać dziennika konsoli: { $error }
ui-misc-jobs-load-failed = Nie udało się odczytać zadań: { $error }
ui-misc-jobs-saved = Zapisano. Nowe ustawienia obowiązują od następnego uruchomienia.
ui-misc-jobs-need-name-script = Nowe zadanie wymaga nazwy i skryptu.
ui-misc-jobs-duplicate = Zadanie o nazwie { $name } już istnieje.
ui-misc-jobs-added = Dodano. Ustaw harmonogram lub zdarzenia, a następnie zapisz.
ui-misc-help-need-vault = Najpierw otwórz skarbiec: w nim przechowywane są Twoje własne strony pomocy.
ui-misc-help-default-page-name = Moja strona
ui-misc-help-fallback-title = Strona
ui-misc-help-copy-name = { $title } (moja kopia)
ui-misc-help-saved = Zapisano „{ $name }”.
ui-misc-help-deleted = Strona została usunięta.
ui-misc-help-delete-failed = Nie udało się usunąć strony: { $error }
ui-misc-help-unknown-link = Żadna strona pomocy nie nazywa się „{ $target }”.
ui-misc-help-load-failed = Nie udało się odczytać Twoich stron pomocy: { $error }
ui-misc-poll-failed = Sprawdzanie skarbca nie powiodło się: { $error }
ui-misc-studio-opened = Otwarto { $path }
ui-misc-studio-open-failed = Nie udało się otworzyć { $path }: { $error }
ui-misc-studio-saved = Zapisano skrypt w { $path }
ui-misc-studio-save-failed = Nie udało się zapisać skryptu: { $error }
ui-misc-studio-result = Wynik: { $value }
ui-misc-studio-error = Błąd skryptu: { $error }
ui-misc-jobs-reading = Wczytywanie zadań…
ui-misc-console-cut = … (skrócono)
ui-misc-console-script-finished = zakończono
ui-misc-console-script-timeout = przekroczono limit czasu
ui-misc-console-script-failed = zakończono błędem (kod wyjścia { $code })
ui-misc-console-script-line = skrypt { $job } { $how }
ui-misc-choice-no-item = wiadomość wyboru nadeszła bez elementu wyboru
ui-misc-choice-already-answered = na wybór już odpowiedziano
ui-misc-choice-bad-options = wybrane opcje nie pasują do elementu
ui-misc-choice-bad-option-num = opcja { $number } nie znajduje się na fiszce
ui-misc-choice-nothing-chosen = zażądano wysłania, mimo że nic nie wybrano
ui-misc-nav-need-vault = ekran { $screen } wymaga otwartego skarbca
ui-misc-console-script-started = uruchomiono { $job }; wyjście pojawi się po zakończeniu
ui-misc-jobs-access-read = odczyt
ui-misc-jobs-access-write = zapis
ui-misc-jobs-access-destructive = destrukcyjny
ui-misc-canvas-badge-card = FISZKA
ui-misc-canvas-badge-note = NOTATKA
ui-misc-canvas-badge-text = TEKST
