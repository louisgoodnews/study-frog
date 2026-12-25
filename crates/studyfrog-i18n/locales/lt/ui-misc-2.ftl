# Draft translation (lt), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (be pavadinimo)
ui-misc-grade-choice-line = Jūsų atsakymas surinko { $pct } % ({ $rule }). Siūlomas įvertinimas: { $rating }.
ui-misc-console-script-text-a11y = Scenarijaus tekstas
ui-misc-console-error-end = pabaigoje
ui-misc-console-error-line = { $line } eilutė
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  klaida: { $text }
ui-misc-console-line-event = { $time }s  įvykis { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Išsaugota { $n } užklausa į { $folder }.
   *[other] Išsaugota užklausų ({ $n }) į { $folder }.
}
ui-misc-prompts-not-text = { $name } nėra tekstinis failas. Jei tai PDF, pirmiausia nukopijuokite tekstą į .txt failą.
ui-misc-prompts-file-empty = { $name } yra tuščias.
ui-misc-run-progress-base = { $done } atlikta · { $open } liko
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 pakartojimas)
   *[other] { $base } ({ $n } pakartojimai)
}
ui-misc-clock-one-min = Liko viena minutė
ui-misc-clock-ten-sec = Liko dešimt sekundžių
ui-misc-clock-time-used = Sugaištas laikas { $time }
ui-misc-run-time-line = { $pacing }, sugaišta { $used }
ui-misc-run-time-line-rate = { $pacing }, sugaišta { $used }, { $rate } atsakymų per minutę
ui-misc-contrast-range-error = Pasirinkite nuo { $lo } iki { $hi } elementų palyginimo pratyboms.
ui-misc-contrast-saved = Skirtumas išsaugotas į { $targets }.
ui-misc-focus-break-over = Pertrauka baigėsi.
ui-misc-focus-recorded = Užfiksuotas { $minutes } min. susikaupimo blokas; šiandien { $today } min.
ui-misc-focus-recorded-towards = Užfiksuotas { $minutes } min. susikaupimo blokas tikslui „{ $title }“; šiandien { $today } min.
ui-misc-focus-record-failed = Nepavyko užfiksuoti susikaupimo bloko: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } minutės susikaupimo sesija.
   *[other] { $n } minučių susikaupimo sesija.
}
ui-misc-tutorial-step-1-title = Sukurkite rinkinį
ui-misc-tutorial-step-1-text = Rinkinyje laikoma tai, ko mokotės vienam dalykui. Paspauskite „+ Create“ viršutinėje juostoje, pasirinkite tipą Rinkinys, įveskite pavadinimą ir sukurkite jį.
ui-misc-tutorial-step-2-title = Sukurkite kortelę
ui-misc-tutorial-step-2-text = Dar kartą paspauskite „+ Create“, palikite tipą Kortelė, pasirinkite savo rinkinį kaip pagrindinį ir įrašykite klausimą priekyje bei atsakymą kitoje pusėje.
ui-misc-tutorial-step-3-title = Pakartokite ją
ui-misc-tutorial-step-3-text = Pasirinkite savo rinkinį, pradėkite kartojimą, paspauskite tarpą, kad pamatytumėte atsakymą, ir įvertinkite, kaip gerai jį žinojote, nuo 1 iki 4.
ui-misc-tutorial-step-4-title = Suplanuokite sesiją
ui-misc-tutorial-step-4-text = Pasirinkite dieną kalendoriuje ir pridėkite mokymosi sesiją savo rinkiniui, kad StudyFrog jums primintų.
ui-misc-run-compare-failed = Nepavyko palyginti jūsų atsakymo: { $error }
ui-misc-run-exam-compare-failed = Nepavyko palyginti atsakymo; jis vertinamas 0: { $error }
ui-misc-run-rerate-failed = Nepavyko pakeisti įvertinimo: { $error }
ui-misc-run-format-fit-failed = Nepavyko nuskaityti formato palyginimo: { $error }
ui-misc-run-save-step-failed = Nepavyko išsaugoti jūsų pažangos: { $error }
ui-misc-run-start-failed = Nepavyko pradėti paleidimo: { $error }
ui-misc-run-load-item-failed = Nepavyko įkelti elemento: { $error }
ui-misc-run-item-unloaded = (šio elemento nepavyko įkelti: { $error })
ui-misc-search-failed = Paieška nepavyko: { $error }
ui-misc-console-exported = Konsolės žurnalas įrašytas į { $path }.
ui-misc-console-export-failed = Nepavyko įrašyti konsolės žurnalo: { $error }
ui-misc-jobs-load-failed = Nepavyko nuskaityti užduočių: { $error }
ui-misc-jobs-saved = Išsaugota. Nauji nustatymai galios nuo kito paleidimo.
ui-misc-jobs-need-name-script = Naujai užduočiai reikalingas pavadinimas ir scenarijus.
ui-misc-jobs-duplicate = Užduotis pavadinimu { $name } jau egzistuoja.
ui-misc-jobs-added = Pridėta. Nustatykite tvarkaraštį arba įvykius, tada išsaugokite.
ui-misc-help-need-vault = Pirmiausia atidarykite saugyklą: joje laikomi jūsų pagalbos puslapiai.
ui-misc-help-default-page-name = Mano puslapis
ui-misc-help-fallback-title = Puslapis
ui-misc-help-copy-name = { $title } (mano kopija)
ui-misc-help-saved = Išsaugota „{ $name }“.
ui-misc-help-deleted = Puslapis ištrintas.
ui-misc-help-delete-failed = Puslapio nepavyko ištrinti: { $error }
ui-misc-help-unknown-link = Nėra pagalbos puslapio pavadinimu „{ $target }“.
ui-misc-help-load-failed = Nepavyko nuskaityti jūsų pagalbos puslapių: { $error }
ui-misc-poll-failed = Saugyklos tikrinimas nepavyko: { $error }
ui-misc-studio-opened = Atidaryta { $path }
ui-misc-studio-open-failed = Nepavyko atidaryti { $path }: { $error }
ui-misc-studio-saved = Scenarijus išsaugotas į { $path }
ui-misc-studio-save-failed = Nepavyko išsaugoti scenarijaus: { $error }
ui-misc-studio-result = Rezultatas: { $value }
ui-misc-studio-error = Scenarijaus klaida: { $error }
ui-misc-jobs-reading = Skaitomos užduotys…
ui-misc-console-cut = … (nukirpta)
ui-misc-console-script-finished = baigta
ui-misc-console-script-timeout = viršijo skirtąjį laiką
ui-misc-console-script-failed = nepavyko (išėjimo kodas { $code })
ui-misc-console-script-line = scenarijus { $job } { $how }
ui-misc-choice-no-item = gautas pasirinkimo pranešimas be pasirinkimo elemento
ui-misc-choice-already-answered = į pasirinkimą jau atsakyta
ui-misc-choice-bad-options = pasirinktos parinktys netinka elementui
ui-misc-choice-bad-option-num = parinkties { $number } kortelėje nėra
ui-misc-choice-nothing-chosen = paprašyta pateikti nieko nepasirinkus
ui-misc-nav-need-vault = ekranui { $screen } reikalinga atidaryta saugykla
ui-misc-console-script-started = paleistas { $job }; jo išvestis pasirodys pasibaigus
ui-misc-jobs-access-read = skaitymas
ui-misc-jobs-access-write = rašymas
ui-misc-jobs-access-destructive = naikinanti
ui-misc-canvas-badge-card = KORTELĖ
ui-misc-canvas-badge-note = UŽRAŠAS
ui-misc-canvas-badge-text = TEKSTAS
