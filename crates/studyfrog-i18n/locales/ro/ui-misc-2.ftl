# Draft translation (ro), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (fără titlu)
ui-misc-grade-choice-line = Răspunsul tău a obținut { $pct } % ({ $rule }). Evaluare sugerată: { $rating }.
ui-misc-console-script-text-a11y = Textul scriptului
ui-misc-console-error-end = la sfârșit
ui-misc-console-error-line = linia { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  eroare: { $text }
ui-misc-console-line-event = { $time }s  eveniment { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] S-a salvat { $n } prompt în { $folder }.
   *[other] S-au salvat { $n } prompturi în { $folder }.
}
ui-misc-prompts-not-text = { $name } nu este un fișier text. Pentru un PDF, copiază mai întâi textul într-un fișier .txt.
ui-misc-prompts-file-empty = { $name } este gol.
ui-misc-run-progress-base = { $done } făcute · { $open } rămase
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 repetare)
   *[other] { $base } ({ $n } repetări)
}
ui-misc-clock-one-min = A mai rămas un minut
ui-misc-clock-ten-sec = Au mai rămas zece secunde
ui-misc-clock-time-used = Timp folosit { $time }
ui-misc-run-time-line = { $pacing }, folosit { $used }
ui-misc-run-time-line-rate = { $pacing }, folosit { $used }, { $rate } răspunsuri pe minut
ui-misc-contrast-range-error = Alege între { $lo } și { $hi } elemente pentru un exercițiu contrastiv.
ui-misc-contrast-saved = Distincția a fost păstrată în { $targets }.
ui-misc-focus-break-over = Pauza s-a terminat.
ui-misc-focus-recorded = Bloc de concentrare de { $minutes } min înregistrat; { $today } min azi.
ui-misc-focus-recorded-towards = Bloc de concentrare de { $minutes } min înregistrat pentru "{ $title }"; { $today } min azi.
ui-misc-focus-record-failed = Nu s-a putut înregistra blocul de concentrare: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sesiune de concentrare de { $n } minut.
   *[other] Sesiune de concentrare de { $n } minute.
}
ui-misc-tutorial-step-1-title = Creează un pachet
ui-misc-tutorial-step-1-text = Un pachet păstrează ceea ce înveți pentru o materie. Apasă "+ Creează" în bara de sus, alege Pachet ca tip, dă-i un nume și creează-l.
ui-misc-tutorial-step-2-title = Creează un cartonaș
ui-misc-tutorial-step-2-text = Apasă din nou "+ Creează", păstrează Cartonaș ca tip, alege pachetul tău ca părinte și scrie o întrebare pe față și răspunsul pe verso.
ui-misc-tutorial-step-3-title = Repetă-l
ui-misc-tutorial-step-3-text = Alege pachetul, pornește recapitularea, apasă Spațiu pentru a vedea răspunsul și evaluează de la 1 la 4 cât de bine l-ai știut.
ui-misc-tutorial-step-4-title = Planifică o sesiune
ui-misc-tutorial-step-4-text = Alege o zi în calendar și adaugă o sesiune de studiu pentru pachetul tău, astfel încât StudyFrog să-ți reamintească.
ui-misc-run-compare-failed = Nu s-a putut compara răspunsul tău: { $error }
ui-misc-run-exam-compare-failed = Nu s-a putut compara un răspuns; se punctează cu 0: { $error }
ui-misc-run-rerate-failed = Nu s-a putut schimba evaluarea: { $error }
ui-misc-run-format-fit-failed = Nu s-a putut citi comparația de formate: { $error }
ui-misc-run-save-step-failed = Nu s-a putut salva progresul tău: { $error }
ui-misc-run-start-failed = Nu s-a putut porni runda: { $error }
ui-misc-run-load-item-failed = Nu s-a putut încărca un element: { $error }
ui-misc-run-item-unloaded = (acest element nu a putut fi încărcat: { $error })
ui-misc-search-failed = Căutarea a eșuat: { $error }
ui-misc-console-exported = Jurnalul consolei a fost scris în { $path }.
ui-misc-console-export-failed = Nu s-a putut scrie jurnalul consolei: { $error }
ui-misc-jobs-load-failed = Nu s-au putut citi sarcinile: { $error }
ui-misc-jobs-saved = Salvat. Noile setări se aplică de la următoarea rulare.
ui-misc-jobs-need-name-script = O sarcină nouă are nevoie de un nume și de un script.
ui-misc-jobs-duplicate = Există deja o sarcină numită { $name }.
ui-misc-jobs-added = Adăugat. Setează programul sau evenimentele, apoi salvează.
ui-misc-help-need-vault = Deschide mai întâi un seif: propriile tale pagini de ajutor sunt păstrate în el.
ui-misc-help-default-page-name = Pagina mea
ui-misc-help-fallback-title = Pagină
ui-misc-help-copy-name = { $title } (copia mea)
ui-misc-help-saved = Salvat "{ $name }".
ui-misc-help-deleted = Pagina a fost ștearsă.
ui-misc-help-delete-failed = Pagina nu a putut fi ștearsă: { $error }
ui-misc-help-unknown-link = Nicio pagină de ajutor nu se numește "{ $target }".
ui-misc-help-load-failed = Paginile tale de ajutor nu au putut fi citite: { $error }
ui-misc-poll-failed = Verificarea seifului a eșuat: { $error }
ui-misc-studio-opened = Deschis { $path }
ui-misc-studio-open-failed = Nu s-a putut deschide { $path }: { $error }
ui-misc-studio-saved = Script salvat în { $path }
ui-misc-studio-save-failed = Nu s-a putut salva scriptul: { $error }
ui-misc-studio-result = Rezultat: { $value }
ui-misc-studio-error = Eroare de script: { $error }
ui-misc-jobs-reading = Se citesc sarcinile…
ui-misc-console-cut = … (trunchiat)
ui-misc-console-script-finished = finalizat
ui-misc-console-script-timeout = a depășit limita de timp
ui-misc-console-script-failed = a eșuat (cod de ieșire { $code })
ui-misc-console-script-line = scriptul { $job } { $how }
ui-misc-choice-no-item = a sosit un mesaj de alegere fără element de alegere
ui-misc-choice-already-answered = alegerea a primit deja un răspuns
ui-misc-choice-bad-options = opțiunile alese nu se potrivesc cu elementul
ui-misc-choice-bad-option-num = opțiunea { $number } nu este pe card
ui-misc-choice-nothing-chosen = s-a solicitat trimiterea fără nimic ales
ui-misc-nav-need-vault = ecranul { $screen } are nevoie de un seif deschis
ui-misc-console-script-started = a pornit { $job }; ieșirea sa va urma la finalizare
ui-misc-jobs-access-read = citire
ui-misc-jobs-access-write = scriere
ui-misc-jobs-access-destructive = distructiv
ui-misc-canvas-badge-card = CARD
ui-misc-canvas-badge-note = NOTĂ
ui-misc-canvas-badge-text = TEXT
