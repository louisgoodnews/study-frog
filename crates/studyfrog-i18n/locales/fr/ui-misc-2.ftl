# Draft translation (fr), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (sans titre)
ui-misc-grade-choice-line = Votre réponse a obtenu { $pct } % ({ $rule }). Évaluation suggérée : { $rating }.
ui-misc-console-script-text-a11y = Texte du script
ui-misc-console-error-end = à la fin
ui-misc-console-error-line = ligne { $line }
ui-misc-console-error-detail = { $where } : { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  erreur : { $text }
ui-misc-console-line-event = { $time }s  événement { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout : { $text }
ui-misc-console-line-stderr = { $time }s  stderr : { $text }
ui-misc-prompts-exported = { $n ->
    [one] { $n } prompt enregistré dans { $folder }.
   *[other] { $n } prompts enregistrés dans { $folder }.
}
ui-misc-prompts-not-text = { $name } n'est pas un fichier texte. Pour un PDF, copiez d'abord son texte dans un fichier .txt.
ui-misc-prompts-file-empty = { $name } est vide.
ui-misc-run-progress-base = { $done } terminés · { $open } restants
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 répétition)
   *[other] { $base } ({ $n } répétitions)
}
ui-misc-clock-one-min = Plus qu'une minute
ui-misc-clock-ten-sec = Plus que dix secondes
ui-misc-clock-time-used = Temps utilisé { $time }
ui-misc-run-time-line = { $pacing }, utilisé { $used }
ui-misc-run-time-line-rate = { $pacing }, utilisé { $used }, { $rate } réponses par minute
ui-misc-contrast-range-error = Choisissez entre { $lo } et { $hi } éléments pour un exercice contrastif.
ui-misc-contrast-saved = Distinction enregistrée dans { $targets }.
ui-misc-focus-break-over = La pause est terminée.
ui-misc-focus-recorded = Bloc de concentration de { $minutes } min enregistré ; { $today } min aujourd'hui.
ui-misc-focus-recorded-towards = Bloc de concentration de { $minutes } min enregistré pour « { $title } » ; { $today } min aujourd'hui.
ui-misc-focus-record-failed = Impossible d'enregistrer le bloc de concentration : { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Session de concentration de { $n } minute.
   *[other] Session de concentration de { $n } minutes.
}
ui-misc-tutorial-step-1-title = Créer une pile
ui-misc-tutorial-step-1-text = Une pile contient ce que vous apprenez pour une matière. Appuyez sur « + Créer » dans la barre supérieure, choisissez Pile comme type, donnez-lui un nom et créez-la.
ui-misc-tutorial-step-2-title = Créer une carte
ui-misc-tutorial-step-2-text = Appuyez de nouveau sur « + Créer », gardez Carte comme type, choisissez votre pile comme parent et écrivez une question au recto et la réponse au verso.
ui-misc-tutorial-step-3-title = La réviser
ui-misc-tutorial-step-3-text = Choisissez votre pile, lancez la révision, appuyez sur Espace pour voir la réponse et évaluez votre maîtrise de 1 à 4.
ui-misc-tutorial-step-4-title = Planifier une session
ui-misc-tutorial-step-4-text = Choisissez un jour dans le calendrier et ajoutez une session d'étude pour votre pile, afin que StudyFrog vous le rappelle.
ui-misc-run-compare-failed = Impossible de comparer votre réponse : { $error }
ui-misc-run-exam-compare-failed = Impossible de comparer une réponse ; elle compte pour 0 : { $error }
ui-misc-run-rerate-failed = Impossible de modifier l'évaluation : { $error }
ui-misc-run-format-fit-failed = Impossible de lire la comparaison des formats : { $error }
ui-misc-run-save-step-failed = Impossible d'enregistrer votre progression : { $error }
ui-misc-run-start-failed = Impossible de démarrer la session : { $error }
ui-misc-run-load-item-failed = Impossible de charger un élément : { $error }
ui-misc-run-item-unloaded = (cet élément n'a pas pu être chargé : { $error })
ui-misc-search-failed = Échec de la recherche : { $error }
ui-misc-console-exported = Le journal de la console a été écrit dans { $path }.
ui-misc-console-export-failed = Impossible d'écrire le journal de la console : { $error }
ui-misc-jobs-load-failed = Impossible de lire les tâches : { $error }
ui-misc-jobs-saved = Enregistré. Les nouveaux paramètres s'appliquent dès la prochaine exécution.
ui-misc-jobs-need-name-script = Une nouvelle tâche nécessite un nom et un script.
ui-misc-jobs-duplicate = Une tâche appelée { $name } existe déjà.
ui-misc-jobs-added = Ajouté. Définissez son planning ou ses événements, puis enregistrez.
ui-misc-help-need-vault = Ouvrez d'abord un coffre : vos propres pages d'aide y sont conservées.
ui-misc-help-default-page-name = Ma page
ui-misc-help-fallback-title = Page
ui-misc-help-copy-name = { $title } (ma copie)
ui-misc-help-saved = « { $name } » enregistré.
ui-misc-help-deleted = La page a été supprimée.
ui-misc-help-delete-failed = La page n'a pas pu être supprimée : { $error }
ui-misc-help-unknown-link = Aucune page d'aide ne s'appelle « { $target } ».
ui-misc-help-load-failed = Impossible de lire vos pages d'aide : { $error }
ui-misc-poll-failed = La vérification du coffre a échoué : { $error }
ui-misc-studio-opened = { $path } ouvert
ui-misc-studio-open-failed = Échec de l'ouverture de { $path } : { $error }
ui-misc-studio-saved = Script enregistré dans { $path }
ui-misc-studio-save-failed = Échec de l'enregistrement du script : { $error }
ui-misc-studio-result = Résultat : { $value }
ui-misc-studio-error = Erreur de script : { $error }
ui-misc-jobs-reading = Lecture des tâches…
ui-misc-console-cut = … (tronqué)
ui-misc-console-script-finished = terminé
ui-misc-console-script-timeout = a dépassé son délai d'attente
ui-misc-console-script-failed = a échoué (code de sortie { $code })
ui-misc-console-script-line = script { $job } { $how }
ui-misc-choice-no-item = un message de choix est arrivé sans élément de choix
ui-misc-choice-already-answered = le choix a déjà reçu une réponse
ui-misc-choice-bad-options = les options choisies ne correspondent pas à l'élément
ui-misc-choice-bad-option-num = l'option { $number } ne figure pas sur la carte
ui-misc-choice-nothing-chosen = envoi demandé alors que rien n'est sélectionné
ui-misc-nav-need-vault = l'écran { $screen } nécessite un coffre ouvert
ui-misc-console-script-started = { $job } démarré ; sa sortie suivra lorsqu'il se terminera
ui-misc-jobs-access-read = lecture
ui-misc-jobs-access-write = écriture
ui-misc-jobs-access-destructive = destructeur
ui-misc-canvas-badge-card = CARTE
ui-misc-canvas-badge-note = NOTE
ui-misc-canvas-badge-text = TEXTE
