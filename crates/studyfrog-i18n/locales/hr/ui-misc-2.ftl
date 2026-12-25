# Draft translation (hr), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (bez naslova)
ui-misc-grade-choice-line = Vaš je odgovor ostvario { $pct } % ({ $rule }). Predložena ocjena: { $rating }.
ui-misc-console-script-text-a11y = Tekst skripte
ui-misc-console-error-end = na kraju
ui-misc-console-error-line = redak { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  greška: { $text }
ui-misc-console-line-event = { $time }s  događaj { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Spremljen { $n } upit u { $folder }.
   *[other] Spremljeno { $n } upita u { $folder }.
}
ui-misc-prompts-not-text = { $name } nije tekstualna datoteka. Za PDF prvo kopirajte tekst u .txt datoteku.
ui-misc-prompts-file-empty = { $name } je prazna.
ui-misc-run-progress-base = { $done } gotovo · { $open } preostalo
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 ponavljanje)
   *[other] { $base } ({ $n } ponavljanja)
}
ui-misc-clock-one-min = Preostala je jedna minuta
ui-misc-clock-ten-sec = Preostalo je deset sekundi
ui-misc-clock-time-used = Utrošeno vrijeme { $time }
ui-misc-run-time-line = { $pacing }, utrošeno { $used }
ui-misc-run-time-line-rate = { $pacing }, utrošeno { $used }, { $rate } odgovora u minuti
ui-misc-contrast-range-error = Odaberite { $lo } do { $hi } stavki za vježbu razlikovanja.
ui-misc-contrast-saved = Razlika spremljena u { $targets }.
ui-misc-focus-break-over = Pauza je završila.
ui-misc-focus-recorded = Blok fokusa od { $minutes } min zabilježen; danas { $today } min.
ui-misc-focus-recorded-towards = Blok fokusa od { $minutes } min zabilježen za "{ $title }"; danas { $today } min.
ui-misc-focus-record-failed = Blok fokusa nije moguće zabilježiti: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sesija fokusa od { $n } minute.
   *[other] Sesija fokusa od { $n } minuta.
}
ui-misc-tutorial-step-1-title = Izradite špil
ui-misc-tutorial-step-1-text = Špil drži ono što učite za jedan predmet. Pritisnite "+ Izradi" na gornjoj traci, odaberite Špil kao vrstu, dajte mu naziv i izradite ga.
ui-misc-tutorial-step-2-title = Izradite karticu
ui-misc-tutorial-step-2-text = Ponovno pritisnite "+ Izradi", ostavite Kartica kao vrstu, odaberite svoj špil kao nadređeni te napišite pitanje na prednju stranu i odgovor na stražnju.
ui-misc-tutorial-step-3-title = Vježbajte je
ui-misc-tutorial-step-3-text = Odaberite svoj špil, pokrenite vježbanje, pritisnite Razmaknicu da vidite odgovor i ocijenite od 1 do 4 koliko ste je znali.
ui-misc-tutorial-step-4-title = Planirajte sesiju
ui-misc-tutorial-step-4-text = Odaberite dan u kalendaru i dodajte sesiju učenja za svoj špil kako bi vas StudyFrog podsjetio.
ui-misc-run-compare-failed = Vaš odgovor nije moguće usporediti: { $error }
ui-misc-run-exam-compare-failed = Odgovor nije moguće usporediti; računa se kao 0: { $error }
ui-misc-run-rerate-failed = Ocjenu nije moguće promijeniti: { $error }
ui-misc-run-format-fit-failed = Usporedbu formata nije moguće pročitati: { $error }
ui-misc-run-save-step-failed = Vaš napredak nije moguće spremiti: { $error }
ui-misc-run-start-failed = Pokretanje nije uspjelo: { $error }
ui-misc-run-load-item-failed = Stavku nije moguće učitati: { $error }
ui-misc-run-item-unloaded = (ovu stavku nije bilo moguće učitati: { $error })
ui-misc-search-failed = Pretraga nije uspjela: { $error }
ui-misc-console-exported = Zapisnik konzole zapisan je u { $path }.
ui-misc-console-export-failed = Zapisnik konzole nije moguće zapisati: { $error }
ui-misc-jobs-load-failed = Poslove nije moguće pročitati: { $error }
ui-misc-jobs-saved = Spremljeno. Nove postavke vrijede od sljedećeg pokretanja.
ui-misc-jobs-need-name-script = Novi posao treba naziv i skriptu.
ui-misc-jobs-duplicate = Posao pod nazivom { $name } već postoji.
ui-misc-jobs-added = Dodano. Postavite njegov raspored ili događaje, zatim spremite.
ui-misc-help-need-vault = Prvo otvorite trezor: vaše vlastite stranice pomoći čuvaju se u njemu.
ui-misc-help-default-page-name = Moja stranica
ui-misc-help-fallback-title = Stranica
ui-misc-help-copy-name = { $title } (moja kopija)
ui-misc-help-saved = Spremljeno "{ $name }".
ui-misc-help-deleted = Stranica je izbrisana.
ui-misc-help-delete-failed = Stranicu nije moguće izbrisati: { $error }
ui-misc-help-unknown-link = Nijedna stranica pomoći se ne zove "{ $target }".
ui-misc-help-load-failed = Vaše stranice pomoći nije moguće pročitati: { $error }
ui-misc-poll-failed = Provjera trezora nije uspjela: { $error }
ui-misc-studio-opened = Otvoreno { $path }
ui-misc-studio-open-failed = Otvaranje { $path } nije uspjelo: { $error }
ui-misc-studio-saved = Skripta spremljena u { $path }
ui-misc-studio-save-failed = Spremanje skripte nije uspjelo: { $error }
ui-misc-studio-result = Rezultat: { $value }
ui-misc-studio-error = Pogreška skripte: { $error }
ui-misc-jobs-reading = Čitanje zadataka…
ui-misc-console-cut = … (skraćeno)
ui-misc-console-script-finished = završeno
ui-misc-console-script-timeout = prekoračilo je vremensko ograničenje
ui-misc-console-script-failed = nije uspjelo (izlazni kod { $code })
ui-misc-console-script-line = skripta { $job } { $how }
ui-misc-choice-no-item = stigla je poruka izbora bez stavke izbora
ui-misc-choice-already-answered = na izbor je već odgovoreno
ui-misc-choice-bad-options = odabrane opcije ne odgovaraju stavci
ui-misc-choice-bad-option-num = opcija { $number } nije na kartici
ui-misc-choice-nothing-chosen = zatraženo je slanje bez ičega odabranog
ui-misc-nav-need-vault = zaslon { $screen } zahtijeva otvoreni trezor
ui-misc-console-script-started = pokrenuto { $job }; izlaz će se prikazati nakon završetka
ui-misc-jobs-access-read = čitanje
ui-misc-jobs-access-write = pisanje
ui-misc-jobs-access-destructive = destruktivan
ui-misc-canvas-badge-card = KARTICA
ui-misc-canvas-badge-note = BILJEŠKA
ui-misc-canvas-badge-text = TEKST
