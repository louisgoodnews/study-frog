# Draft translation (is), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (án titils)
ui-misc-grade-choice-line = Svarið þitt fékk { $pct } % ({ $rule }). Tillaga að einkunn: { $rating }.
ui-misc-console-script-text-a11y = Skriftutexti
ui-misc-console-error-end = í lokin
ui-misc-console-error-line = lína { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  villa: { $text }
ui-misc-console-line-event = { $time }s  atburður { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Vistaði { $n } kvaðningu í { $folder }.
   *[other] Vistaði { $n } kvaðningar í { $folder }.
}
ui-misc-prompts-not-text = { $name } er ekki textaskrá. Fyrir PDF skaltu afrita textann í .txt-skrá fyrst.
ui-misc-prompts-file-empty = { $name } er tóm.
ui-misc-run-progress-base = { $done } lokið · { $open } eftir
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 endurtekning)
   *[other] { $base } ({ $n } endurtekningar)
}
ui-misc-clock-one-min = Ein mínúta eftir
ui-misc-clock-ten-sec = Tíu sekúndur eftir
ui-misc-clock-time-used = Notaður tími { $time }
ui-misc-run-time-line = { $pacing }, notað { $used }
ui-misc-run-time-line-rate = { $pacing }, notað { $used }, { $rate } svör á mínútu
ui-misc-contrast-range-error = Veldu { $lo } til { $hi } atriði fyrir samanburðaræfingu.
ui-misc-contrast-saved = Vistaði aðgreininguna í { $targets }.
ui-misc-focus-break-over = Hléinu er lokið.
ui-misc-focus-recorded = Einbeitingarlota upp á { $minutes } mín skráð; { $today } mín í dag.
ui-misc-focus-recorded-towards = Einbeitingarlota upp á { $minutes } mín skráð fyrir "{ $title }"; { $today } mín í dag.
ui-misc-focus-record-failed = Ekki tókst að skrá einbeitingarlotuna: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Einbeitingarlota í { $n } mínútu.
   *[other] Einbeitingarlota í { $n } mínútur.
}
ui-misc-tutorial-step-1-title = Búðu til bunka
ui-misc-tutorial-step-1-text = Bunki geymir það sem þú lærir fyrir eitt fag. Ýttu á "+ Búa til" á efstu stikunni, veldu Bunki sem tegund, gefðu honum nafn og búðu hann til.
ui-misc-tutorial-step-2-title = Búðu til spjald
ui-misc-tutorial-step-2-text = Ýttu aftur á "+ Búa til", hafðu Spjald sem tegund, veldu bunkann þinn sem yfiratriði og skrifaðu spurningu á framhliðina og svarið á bakhliðina.
ui-misc-tutorial-step-3-title = Æfðu það
ui-misc-tutorial-step-3-text = Veldu bunkann þinn, byrjaðu æfinguna, ýttu á Bilslá til að sjá svarið og gefðu einkunn frá 1 til 4 eftir því hversu vel þú kunnir það.
ui-misc-tutorial-step-4-title = Skipuleggðu lotu
ui-misc-tutorial-step-4-text = Veldu dag í dagatalinu og bættu við námslotu fyrir bunkann þinn svo StudyFrog minni þig á hana.
ui-misc-run-compare-failed = Ekki tókst að bera saman svarið þitt: { $error }
ui-misc-run-exam-compare-failed = Ekki tókst að bera saman svar; það telur 0: { $error }
ui-misc-run-rerate-failed = Ekki tókst að breyta einkunninni: { $error }
ui-misc-run-format-fit-failed = Ekki tókst að lesa sniðsamanburðinn: { $error }
ui-misc-run-save-step-failed = Ekki tókst að vista framvinduna þína: { $error }
ui-misc-run-start-failed = Ekki tókst að hefja lotuna: { $error }
ui-misc-run-load-item-failed = Ekki tókst að hlaða atriði: { $error }
ui-misc-run-item-unloaded = (ekki tókst að hlaða þessu atriði: { $error })
ui-misc-search-failed = Leit mistókst: { $error }
ui-misc-console-exported = Stjórnborðsskráin var skrifuð í { $path }.
ui-misc-console-export-failed = Ekki tókst að skrifa stjórnborðsskrána: { $error }
ui-misc-jobs-load-failed = Ekki tókst að lesa verkin: { $error }
ui-misc-jobs-saved = Vistað. Nýju stillingarnar gilda frá næstu keyrslu.
ui-misc-jobs-need-name-script = Nýtt verk þarf nafn og skriftu.
ui-misc-jobs-duplicate = Verk sem heitir { $name } er þegar til.
ui-misc-jobs-added = Bætt við. Stilltu áætlun þess eða atburði og vistaðu síðan.
ui-misc-help-need-vault = Opnaðu hvelfingu fyrst: þínar eigin hjálparsíður eru geymdar í henni.
ui-misc-help-default-page-name = Mín síða
ui-misc-help-fallback-title = Síða
ui-misc-help-copy-name = { $title } (mínt eintak)
ui-misc-help-saved = Vistaði "{ $name }".
ui-misc-help-deleted = Síðunni var eytt.
ui-misc-help-delete-failed = Ekki tókst að eyða síðunni: { $error }
ui-misc-help-unknown-link = Engin hjálparsíða heitir "{ $target }".
ui-misc-help-load-failed = Ekki tókst að lesa hjálparsíðurnar þínar: { $error }
ui-misc-poll-failed = Athugun á hvelfingunni mistókst: { $error }
ui-misc-studio-opened = Opnaði { $path }
ui-misc-studio-open-failed = Mistókst að opna { $path }: { $error }
ui-misc-studio-saved = Skrifta vistuð í { $path }
ui-misc-studio-save-failed = Mistókst að vista skriftu: { $error }
ui-misc-studio-result = Niðurstaða: { $value }
ui-misc-studio-error = Skriftuvilla: { $error }
ui-misc-jobs-reading = Les verkin…
ui-misc-console-cut = … (klippt)
ui-misc-console-script-finished = lauk
ui-misc-console-script-timeout = fór yfir tímamörk
ui-misc-console-script-failed = mistókst (útgöngukóði { $code })
ui-misc-console-script-line = skrifta { $job } { $how }
ui-misc-choice-no-item = valskilaboð bárust án valatriðis
ui-misc-choice-already-answered = valinu hefur þegar verið svarað
ui-misc-choice-bad-options = valdir möguleikar passa ekki við atriðið
ui-misc-choice-bad-option-num = valkostur { $number } er ekki á spjaldinu
ui-misc-choice-nothing-chosen = beðið um skil þegar ekkert er valið
ui-misc-nav-need-vault = skjárinn { $screen } þarf opna geymslu
ui-misc-console-script-started = hóf { $job }; úttak þess birtist þegar því lýkur
ui-misc-jobs-access-read = lesa
ui-misc-jobs-access-write = skrifa
ui-misc-jobs-access-destructive = eyðandi
ui-misc-canvas-badge-card = SPJALD
ui-misc-canvas-badge-note = GLÓSA
ui-misc-canvas-badge-text = TEXTI
