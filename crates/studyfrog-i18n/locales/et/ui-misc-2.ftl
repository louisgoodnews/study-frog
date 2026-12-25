# Draft translation (et), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (pealkirjata)
ui-misc-grade-choice-line = Sinu vastus sai { $pct } % ({ $rule }). Soovitatav hinnang: { $rating }.
ui-misc-console-script-text-a11y = Skripti tekst
ui-misc-console-error-end = lõpus
ui-misc-console-error-line = rida { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  viga: { $text }
ui-misc-console-line-event = { $time }s  sündmus { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Salvestati { $n } viip kausta { $folder }.
   *[other] Salvestati { $n } viipa kausta { $folder }.
}
ui-misc-prompts-not-text = { $name } ei ole tekstifail. PDF-i jaoks kopeeri selle tekst esmalt .txt-faili.
ui-misc-prompts-file-empty = { $name } on tühi.
ui-misc-run-progress-base = { $done } tehtud · { $open } jäänud
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 kordus)
   *[other] { $base } ({ $n } kordust)
}
ui-misc-clock-one-min = Üks minut jäänud
ui-misc-clock-ten-sec = Kümme sekundit jäänud
ui-misc-clock-time-used = Kulunud aeg { $time }
ui-misc-run-time-line = { $pacing }, kulunud { $used }
ui-misc-run-time-line-rate = { $pacing }, kulunud { $used }, { $rate } vastust minutis
ui-misc-contrast-range-error = Vali võrdlusharjutuseks { $lo } kuni { $hi } üksust.
ui-misc-contrast-saved = Eristus salvestatud asukohta { $targets }.
ui-misc-focus-break-over = Paus on läbi.
ui-misc-focus-recorded = { $minutes } min keskendumisplokk salvestatud; täna { $today } min.
ui-misc-focus-recorded-towards = { $minutes } min keskendumisplokk salvestatud eesmärgile „{ $title }“; täna { $today } min.
ui-misc-focus-record-failed = Keskendumisplokki ei saanud salvestada: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } minuti pikkune keskendumisseanss.
   *[other] { $n } minuti pikkune keskendumisseanss.
}
ui-misc-tutorial-step-1-title = Looge pakk
ui-misc-tutorial-step-1-text = Pakk sisaldab seda, mida õpite ühe õppeaine jaoks. Vajutage ülemisel ribal „+ Create“, valige tüübiks Pakk, andke nimi ja looge see.
ui-misc-tutorial-step-2-title = Looge kaart
ui-misc-tutorial-step-2-text = Vajutage uuesti „+ Create“, jätke tüübiks Kaart, valige ülemaks oma pakk ning kirjutage küsimus esiküljele ja vastus tagaküljele.
ui-misc-tutorial-step-3-title = Harjutage seda
ui-misc-tutorial-step-3-text = Valige oma pakk, alustage harjutamist, vajutage tühikut, et näha vastust, ja hinnake 1-st 4-ni, kui hästi te seda teadsite.
ui-misc-tutorial-step-4-title = Planeerige sessioon
ui-misc-tutorial-step-4-text = Valige kalendris päev ja lisage oma pakile õppesessioon, et StudyFrog teile meelde tuletaks.
ui-misc-run-compare-failed = Teie vastust ei saanud võrrelda: { $error }
ui-misc-run-exam-compare-failed = Vastust ei saanud võrrelda; see annab 0 punkti: { $error }
ui-misc-run-rerate-failed = Hinnangut ei saanud muuta: { $error }
ui-misc-run-format-fit-failed = Vormingu võrdlust ei saanud lugeda: { $error }
ui-misc-run-save-step-failed = Teie edenemist ei saanud salvestada: { $error }
ui-misc-run-start-failed = Sessiooni ei saanud alustada: { $error }
ui-misc-run-load-item-failed = Üksust ei saanud laadida: { $error }
ui-misc-run-item-unloaded = (seda üksust ei saanud laadida: { $error })
ui-misc-search-failed = Otsing ebaõnnestus: { $error }
ui-misc-console-exported = Konsoolilogi kirjutati asukohta { $path }.
ui-misc-console-export-failed = Konsoolilogi ei saanud kirjutada: { $error }
ui-misc-jobs-load-failed = Töid ei saanud lugeda: { $error }
ui-misc-jobs-saved = Salvestatud. Uued sätted rakenduvad järgmisel käivitamisel.
ui-misc-jobs-need-name-script = Uus töö vajab nime ja skripti.
ui-misc-jobs-duplicate = Töö nimega { $name } on juba olemas.
ui-misc-jobs-added = Lisatud. Määrake selle ajakava või sündmused, seejärel salvestage.
ui-misc-help-need-vault = Avage esmalt hoidla: teie enda abilehed asuvad seal.
ui-misc-help-default-page-name = Minu leht
ui-misc-help-fallback-title = Leht
ui-misc-help-copy-name = { $title } (minu koopia)
ui-misc-help-saved = Salvestatud „{ $name }“.
ui-misc-help-deleted = Leht kustutati.
ui-misc-help-delete-failed = Lehte ei saanud kustutada: { $error }
ui-misc-help-unknown-link = Abilehte nimega „{ $target }“ ei ole.
ui-misc-help-load-failed = Teie abilehti ei saanud lugeda: { $error }
ui-misc-poll-failed = Hoidla kontrollimine ebaõnnestus: { $error }
ui-misc-studio-opened = Avatud { $path }
ui-misc-studio-open-failed = Faili { $path } avamine ebaõnnestus: { $error }
ui-misc-studio-saved = Skript salvestatud asukohta { $path }
ui-misc-studio-save-failed = Skripti salvestamine ebaõnnestus: { $error }
ui-misc-studio-result = Tulemus: { $value }
ui-misc-studio-error = Skripti viga: { $error }
ui-misc-jobs-reading = Tööde lugemine…
ui-misc-console-cut = … (lõigatud)
ui-misc-console-script-finished = lõpetatud
ui-misc-console-script-timeout = ületas ajalimiidi
ui-misc-console-script-failed = ebaõnnestus (väljumiskood { $code })
ui-misc-console-script-line = skript { $job } { $how }
ui-misc-choice-no-item = valikusõnum saabus ilma valikuüksuseta
ui-misc-choice-already-answered = valikule on juba vastatud
ui-misc-choice-bad-options = valitud variandid ei sobi üksusega
ui-misc-choice-bad-option-num = valikut { $number } pole kaardil
ui-misc-choice-nothing-chosen = esitamist taotleti ilma midagi valimata
ui-misc-nav-need-vault = kuva { $screen } vajab avatud hoidlat
ui-misc-console-script-started = käivitati { $job }; selle väljund kuvatakse lõpetamisel
ui-misc-jobs-access-read = lugemine
ui-misc-jobs-access-write = kirjutamine
ui-misc-jobs-access-destructive = kustutav
ui-misc-canvas-badge-card = KAART
ui-misc-canvas-badge-note = MÄRGE
ui-misc-canvas-badge-text = TEKST
