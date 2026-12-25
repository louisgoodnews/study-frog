# Draft translation (ca), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (sense títol)
ui-misc-grade-choice-line = La teva resposta ha obtingut { $pct } % ({ $rule }). Valoració suggerida: { $rating }.
ui-misc-console-script-text-a11y = Text de l'script
ui-misc-console-error-end = al final
ui-misc-console-error-line = línia { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  error: { $text }
ui-misc-console-line-event = { $time }s  esdeveniment { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] S'ha desat { $n } indicació a { $folder }.
   *[other] S'han desat { $n } indicacions a { $folder }.
}
ui-misc-prompts-not-text = { $name } no és un fitxer de text. Per a un PDF, copia primer el text a un fitxer .txt.
ui-misc-prompts-file-empty = { $name } és buit.
ui-misc-run-progress-base = { $done } fets · { $open } restants
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 repetició)
   *[other] { $base } ({ $n } repeticions)
}
ui-misc-clock-one-min = Queda un minut
ui-misc-clock-ten-sec = Queden deu segons
ui-misc-clock-time-used = Temps emprat { $time }
ui-misc-run-time-line = { $pacing }, usat { $used }
ui-misc-run-time-line-rate = { $pacing }, usat { $used }, { $rate } respostes per minut
ui-misc-contrast-range-error = Tria de { $lo } a { $hi } elements per a un exercici contrastiu.
ui-misc-contrast-saved = S'ha desat la distinció a { $targets }.
ui-misc-focus-break-over = El descans s'ha acabat.
ui-misc-focus-recorded = Bloc d'enfocament de { $minutes } min registrat; { $today } min avui.
ui-misc-focus-recorded-towards = Bloc d'enfocament de { $minutes } min registrat per a "{ $title }"; { $today } min avui.
ui-misc-focus-record-failed = No s'ha pogut registrar el bloc d'enfocament: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sessió d'enfocament d'{ $n } minut.
   *[other] Sessió d'enfocament de { $n } minuts.
}
ui-misc-tutorial-step-1-title = Crea una pila
ui-misc-tutorial-step-1-text = Una pila conté el que aprens per a una assignatura. Prem "+ Crea" a la barra superior, tria Pila com a tipus, posa-li un nom i crea-la.
ui-misc-tutorial-step-2-title = Crea una targeta
ui-misc-tutorial-step-2-text = Prem "+ Crea" de nou, mantén Targeta com a tipus, tria la teva pila com a superior i escriu una pregunta a l'anvers i la resposta al revers.
ui-misc-tutorial-step-3-title = Repassa-la
ui-misc-tutorial-step-3-text = Tria la teva pila, inicia el repàs, prem Espai per veure la resposta i valora de l'1 al 4 com de bé la sabies.
ui-misc-tutorial-step-4-title = Planifica una sessió
ui-misc-tutorial-step-4-text = Tria un dia al calendari i afegeix una sessió d'estudi per a la teva pila, perquè StudyFrog t'ho recordi.
ui-misc-run-compare-failed = No s'ha pogut comparar la teva resposta: { $error }
ui-misc-run-exam-compare-failed = No s'ha pogut comparar una resposta; compta 0: { $error }
ui-misc-run-rerate-failed = No s'ha pogut canviar la valoració: { $error }
ui-misc-run-format-fit-failed = No s'ha pogut llegir la comparació de formats: { $error }
ui-misc-run-save-step-failed = No s'ha pogut desar el teu progrés: { $error }
ui-misc-run-start-failed = No s'ha pogut iniciar la sessió: { $error }
ui-misc-run-load-item-failed = No s'ha pogut carregar un element: { $error }
ui-misc-run-item-unloaded = (no s'ha pogut carregar aquest element: { $error })
ui-misc-search-failed = Ha fallat la cerca: { $error }
ui-misc-console-exported = El registre de la consola s'ha escrit a { $path }.
ui-misc-console-export-failed = No s'ha pogut escriure el registre de la consola: { $error }
ui-misc-jobs-load-failed = No s'han pogut llegir les tasques: { $error }
ui-misc-jobs-saved = Desat. La nova configuració s'aplica a partir de la propera execució.
ui-misc-jobs-need-name-script = Una tasca nova necessita un nom i un script.
ui-misc-jobs-duplicate = Ja existeix una tasca anomenada { $name }.
ui-misc-jobs-added = Afegida. Configura'n la programació o els esdeveniments i desa-ho.
ui-misc-help-need-vault = Obre primer un magatzem: les teves pàgines d'ajuda s'hi desen.
ui-misc-help-default-page-name = La meva pàgina
ui-misc-help-fallback-title = Pàgina
ui-misc-help-copy-name = { $title } (la meva còpia)
ui-misc-help-saved = S'ha desat "{ $name }".
ui-misc-help-deleted = S'ha suprimit la pàgina.
ui-misc-help-delete-failed = No s'ha pogut suprimir la pàgina: { $error }
ui-misc-help-unknown-link = Cap pàgina d'ajuda es diu "{ $target }".
ui-misc-help-load-failed = No s'han pogut llegir les teves pàgines d'ajuda: { $error }
ui-misc-poll-failed = Ha fallat la comprovació del magatzem: { $error }
ui-misc-studio-opened = Obert { $path }
ui-misc-studio-open-failed = No s'ha pogut obrir { $path }: { $error }
ui-misc-studio-saved = Script desat a { $path }
ui-misc-studio-save-failed = No s'ha pogut desar l'script: { $error }
ui-misc-studio-result = Resultat: { $value }
ui-misc-studio-error = Error d'script: { $error }
ui-misc-jobs-reading = S'estan llegint les tasques…
ui-misc-console-cut = … (retallat)
ui-misc-console-script-finished = ha acabat
ui-misc-console-script-timeout = ha superat el temps límit
ui-misc-console-script-failed = ha fallat (codi de sortida { $code })
ui-misc-console-script-line = script { $job } { $how }
ui-misc-choice-no-item = ha arribat un missatge d'elecció sense element d'elecció
ui-misc-choice-already-answered = l'elecció ja està resposta
ui-misc-choice-bad-options = les opcions triades no encaixen amb l'element
ui-misc-choice-bad-option-num = l'opció { $number } no és a la targeta
ui-misc-choice-nothing-chosen = s'ha sol·licitat l'enviament sense res triat
ui-misc-nav-need-vault = la pantalla { $screen } necessita una cambra oberta
ui-misc-console-script-started = s'ha iniciat { $job }; la seva sortida es mostrarà quan acabi
ui-misc-jobs-access-read = lectura
ui-misc-jobs-access-write = escriptura
ui-misc-jobs-access-destructive = destructiu
ui-misc-canvas-badge-card = TARGETA
ui-misc-canvas-badge-note = NOTA
ui-misc-canvas-badge-text = TEXT
