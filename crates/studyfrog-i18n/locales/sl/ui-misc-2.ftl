# Draft translation (sl), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (brez naslova)
ui-misc-grade-choice-line = Vaš odgovor je dosegel { $pct } % ({ $rule }). Predlagana ocena: { $rating }.
ui-misc-console-script-text-a11y = Besedilo skripta
ui-misc-console-error-end = na koncu
ui-misc-console-error-line = vrstica { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  napaka: { $text }
ui-misc-console-line-event = { $time }s  dogodek { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Shranjen { $n } poziv v { $folder }.
   *[other] Shranjenih { $n } pozivov v { $folder }.
}
ui-misc-prompts-not-text = { $name } ni besedilna datoteka. Za PDF najprej kopirajte besedilo v datoteko .txt.
ui-misc-prompts-file-empty = { $name } je prazna.
ui-misc-run-progress-base = { $done } opravljenih · { $open } preostalih
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 ponovitev)
   *[other] { $base } ({ $n } ponovitev)
}
ui-misc-clock-one-min = Še ena minuta
ui-misc-clock-ten-sec = Še deset sekund
ui-misc-clock-time-used = Porabljen čas { $time }
ui-misc-run-time-line = { $pacing }, porabljeno { $used }
ui-misc-run-time-line-rate = { $pacing }, porabljeno { $used }, { $rate } odgovorov na minuto
ui-misc-contrast-range-error = Izberite { $lo } do { $hi } elementov za vajo razlikovanja.
ui-misc-contrast-saved = Razlika shranjena v { $targets }.
ui-misc-focus-break-over = Odmor je končan.
ui-misc-focus-recorded = Blok osredotočenosti { $minutes } min zabeležen; danes { $today } min.
ui-misc-focus-recorded-towards = Blok osredotočenosti { $minutes } min zabeležen za "{ $title }"; danes { $today } min.
ui-misc-focus-record-failed = Bloka osredotočenosti ni bilo mogoče zabeležiti: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Seja osredotočenosti za { $n } minuto.
   *[other] Seja osredotočenosti za { $n } minut.
}
ui-misc-tutorial-step-1-title = Ustvarite komplet
ui-misc-tutorial-step-1-text = Komplet hrani to, kar se učite za en predmet. Pritisnite "+ Ustvari" v zgornji vrstici, izberite Komplet kot vrsto, mu dajte ime in ga ustvarite.
ui-misc-tutorial-step-2-title = Ustvarite kartico
ui-misc-tutorial-step-2-text = Ponovno pritisnite "+ Ustvari", obdržite Kartica kot vrsto, izberite svoj komplet kot nadrejenega ter napišite vprašanje na sprednjo stran in odgovor na zadnjo.
ui-misc-tutorial-step-3-title = Vadite jo
ui-misc-tutorial-step-3-text = Izberite svoj komplet, začnite vadbo, pritisnite Preslednico za prikaz odgovora in ocenite z 1 do 4, kako dobro ste jo znali.
ui-misc-tutorial-step-4-title = Načrtujte sejo
ui-misc-tutorial-step-4-text = Izberite dan v koledarju in dodajte učno sejo za svoj komplet, da vas StudyFrog opomni.
ui-misc-run-compare-failed = Vašega odgovora ni bilo mogoče primerjati: { $error }
ui-misc-run-exam-compare-failed = Odgovora ni bilo mogoče primerjati; šteje kot 0: { $error }
ui-misc-run-rerate-failed = Ocene ni bilo mogoče spremeniti: { $error }
ui-misc-run-format-fit-failed = Primerjave oblik ni bilo mogoče prebrati: { $error }
ui-misc-run-save-step-failed = Vašega napredka ni bilo mogoče shraniti: { $error }
ui-misc-run-start-failed = Zagon ni uspel: { $error }
ui-misc-run-load-item-failed = Elementa ni bilo mogoče naložiti: { $error }
ui-misc-run-item-unloaded = (tega elementa ni bilo mogoče naložiti: { $error })
ui-misc-search-failed = Iskanje ni uspelo: { $error }
ui-misc-console-exported = Dnevnik konzole je bil zapisan v { $path }.
ui-misc-console-export-failed = Dnevnika konzole ni bilo mogoče zapisati: { $error }
ui-misc-jobs-load-failed = Opravil ni bilo mogoče prebrati: { $error }
ui-misc-jobs-saved = Shranjeno. Nove nastavitve veljajo od naslednjega zagona.
ui-misc-jobs-need-name-script = Novo opravilo potrebuje ime in skript.
ui-misc-jobs-duplicate = Opravilo z imenom { $name } že obstaja.
ui-misc-jobs-added = Dodano. Nastavite njegov urnik ali dogodke, nato shranite.
ui-misc-help-need-vault = Najprej odprite trezor: vaše lastne strani pomoči so shranjene v njem.
ui-misc-help-default-page-name = Moja stran
ui-misc-help-fallback-title = Stran
ui-misc-help-copy-name = { $title } (moja kopija)
ui-misc-help-saved = Shranjeno "{ $name }".
ui-misc-help-deleted = Stran je bila izbrisana.
ui-misc-help-delete-failed = Strani ni bilo mogoče izbrisati: { $error }
ui-misc-help-unknown-link = Nobena stran pomoči se ne imenuje "{ $target }".
ui-misc-help-load-failed = Vaših strani pomoči ni bilo mogoče prebrati: { $error }
ui-misc-poll-failed = Preverjanje trezorja ni uspelo: { $error }
ui-misc-studio-opened = Odprto { $path }
ui-misc-studio-open-failed = Odpiranje { $path } ni uspelo: { $error }
ui-misc-studio-saved = Skript shranjen v { $path }
ui-misc-studio-save-failed = Shranjevanje skripta ni uspelo: { $error }
ui-misc-studio-result = Rezultat: { $value }
ui-misc-studio-error = Napaka skripta: { $error }
ui-misc-jobs-reading = Branje opravil…
ui-misc-console-cut = … (odrezano)
ui-misc-console-script-finished = končan
ui-misc-console-script-timeout = presegel časovno omejitev
ui-misc-console-script-failed = spodletel (izhodna koda { $code })
ui-misc-console-script-line = skript { $job } { $how }
ui-misc-choice-no-item = prispelo je sporočilo izbire brez elementa izbire
ui-misc-choice-already-answered = izbira je že odgovorjena
ui-misc-choice-bad-options = izbrane možnosti ne ustrezajo elementu
ui-misc-choice-bad-option-num = možnost { $number } ni na kartici
ui-misc-choice-nothing-chosen = zahtevana oddaja brez česar koli izbranega
ui-misc-nav-need-vault = zaslon { $screen } potrebuje odprt trezor
ui-misc-console-script-started = zagnan { $job }; njegov izhod sledi po koncu
ui-misc-jobs-access-read = branje
ui-misc-jobs-access-write = pisanje
ui-misc-jobs-access-destructive = uničujoč
ui-misc-canvas-badge-card = KARTICA
ui-misc-canvas-badge-note = ZAPISEK
ui-misc-canvas-badge-text = BESEDILO
