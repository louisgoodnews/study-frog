# Draft translation (it), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (senza titolo)
ui-misc-grade-choice-line = La tua risposta ha ottenuto { $pct } % ({ $rule }). Valutazione suggerita: { $rating }.
ui-misc-console-script-text-a11y = Testo dello script
ui-misc-console-error-end = alla fine
ui-misc-console-error-line = riga { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  errore: { $text }
ui-misc-console-line-event = { $time }s  evento { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Salvato { $n } prompt in { $folder }.
   *[other] Salvati { $n } prompt in { $folder }.
}
ui-misc-prompts-not-text = { $name } non è un file di testo. Per un PDF, copia prima il testo in un file .txt.
ui-misc-prompts-file-empty = { $name } è vuoto.
ui-misc-run-progress-base = { $done } fatti · { $open } rimasti
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 ripetizione)
   *[other] { $base } ({ $n } ripetizioni)
}
ui-misc-clock-one-min = Manca un minuto
ui-misc-clock-ten-sec = Mancano dieci secondi
ui-misc-clock-time-used = Tempo impiegato { $time }
ui-misc-run-time-line = { $pacing }, impiegato { $used }
ui-misc-run-time-line-rate = { $pacing }, impiegato { $used }, { $rate } risposte al minuto
ui-misc-contrast-range-error = Scegli da { $lo } a { $hi } elementi per un esercizio contrastivo.
ui-misc-contrast-saved = Distinzione salvata in { $targets }.
ui-misc-focus-break-over = La pausa è finita.
ui-misc-focus-recorded = Blocco di concentrazione di { $minutes } min registrato; { $today } min oggi.
ui-misc-focus-recorded-towards = Blocco di concentrazione di { $minutes } min registrato per "{ $title }"; { $today } min oggi.
ui-misc-focus-record-failed = Impossibile registrare il blocco di concentrazione: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sessione di concentrazione di { $n } minuto.
   *[other] Sessione di concentrazione di { $n } minuti.
}
ui-misc-tutorial-step-1-title = Crea un mazzo
ui-misc-tutorial-step-1-text = Un mazzo raccoglie ciò che impari per una materia. Premi "+ Crea" nella barra in alto, scegli Mazzo come tipo, dagli un nome e crealo.
ui-misc-tutorial-step-2-title = Crea una carta
ui-misc-tutorial-step-2-text = Premi di nuovo "+ Crea", lascia Carta come tipo, scegli il tuo mazzo come genitore e scrivi una domanda sul fronte e la risposta sul retro.
ui-misc-tutorial-step-3-title = Ripassala
ui-misc-tutorial-step-3-text = Scegli il tuo mazzo, avvia il ripasso, premi Spazio per vedere la risposta e valuta da 1 a 4 quanto la sapevi.
ui-misc-tutorial-step-4-title = Pianifica una sessione
ui-misc-tutorial-step-4-text = Scegli un giorno nel calendario e aggiungi una sessione di studio per il tuo mazzo, così StudyFrog te lo ricorderà.
ui-misc-run-compare-failed = Impossibile confrontare la risposta: { $error }
ui-misc-run-exam-compare-failed = Impossibile confrontare una risposta; vale 0: { $error }
ui-misc-run-rerate-failed = Impossibile cambiare la valutazione: { $error }
ui-misc-run-format-fit-failed = Impossibile leggere il confronto dei formati: { $error }
ui-misc-run-save-step-failed = Impossibile salvare i progressi: { $error }
ui-misc-run-start-failed = Impossibile avviare la sessione: { $error }
ui-misc-run-load-item-failed = Impossibile caricare un elemento: { $error }
ui-misc-run-item-unloaded = (questo elemento non è stato caricato: { $error })
ui-misc-search-failed = Ricerca non riuscita: { $error }
ui-misc-console-exported = Il registro della console è stato scritto in { $path }.
ui-misc-console-export-failed = Impossibile scrivere il registro della console: { $error }
ui-misc-jobs-load-failed = Impossibile leggere le attività: { $error }
ui-misc-jobs-saved = Salvato. Le nuove impostazioni si applicano dalla prossima esecuzione.
ui-misc-jobs-need-name-script = Una nuova attività richiede un nome e uno script.
ui-misc-jobs-duplicate = Esiste già un'attività chiamata { $name }.
ui-misc-jobs-added = Aggiunta. Imposta la pianificazione o gli eventi, poi salva.
ui-misc-help-need-vault = Apri prima un archivio: le tue pagine di aiuto vengono salvate lì.
ui-misc-help-default-page-name = La mia pagina
ui-misc-help-fallback-title = Pagina
ui-misc-help-copy-name = { $title } (la mia copia)
ui-misc-help-saved = Salvata "{ $name }".
ui-misc-help-deleted = La pagina è stata eliminata.
ui-misc-help-delete-failed = Impossibile eliminare la pagina: { $error }
ui-misc-help-unknown-link = Nessuna pagina di aiuto si chiama "{ $target }".
ui-misc-help-load-failed = Impossibile leggere le tue pagine di aiuto: { $error }
ui-misc-poll-failed = Controllo dell'archivio non riuscito: { $error }
ui-misc-studio-opened = Aperto { $path }
ui-misc-studio-open-failed = Impossibile aprire { $path }: { $error }
ui-misc-studio-saved = Script salvato in { $path }
ui-misc-studio-save-failed = Impossibile salvare lo script: { $error }
ui-misc-studio-result = Risultato: { $value }
ui-misc-studio-error = Errore dello script: { $error }
ui-misc-jobs-reading = Lettura delle attività…
ui-misc-console-cut = … (tagliato)
ui-misc-console-script-finished = terminato
ui-misc-console-script-timeout = ha superato il tempo limite
ui-misc-console-script-failed = non riuscito (codice di uscita { $code })
ui-misc-console-script-line = script { $job } { $how }
ui-misc-choice-no-item = è arrivato un messaggio di scelta senza elemento di scelta
ui-misc-choice-already-answered = la scelta ha già ricevuto una risposta
ui-misc-choice-bad-options = le opzioni scelte non corrispondono all'elemento
ui-misc-choice-bad-option-num = l'opzione { $number } non è sulla carta
ui-misc-choice-nothing-chosen = invio richiesto senza nulla di selezionato
ui-misc-nav-need-vault = la schermata { $screen } richiede un archivio aperto
ui-misc-console-script-started = avviato { $job }; il suo output verrà mostrato al termine
ui-misc-jobs-access-read = lettura
ui-misc-jobs-access-write = scrittura
ui-misc-jobs-access-destructive = distruttivo
ui-misc-canvas-badge-card = SCHEDA
ui-misc-canvas-badge-note = NOTA
ui-misc-canvas-badge-text = TESTO
