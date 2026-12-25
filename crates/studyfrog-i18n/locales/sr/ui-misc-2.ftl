# Draft translation (sr), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (без наслова)
ui-misc-grade-choice-line = Ваш одговор је освојио { $pct } % ({ $rule }). Предложена оцена: { $rating }.
ui-misc-console-script-text-a11y = Текст скрипте
ui-misc-console-error-end = на крају
ui-misc-console-error-line = ред { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }с  { $text }
ui-misc-console-line-command = { $time }с  › { $text }
ui-misc-console-line-error = { $time }с  грешка: { $text }
ui-misc-console-line-event = { $time }с  догађај { $text }
ui-misc-console-line-script = { $time }с  + { $text }
ui-misc-console-line-stdout = { $time }с  stdout: { $text }
ui-misc-console-line-stderr = { $time }с  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Сачуван је { $n } упит у { $folder }.
   *[other] Сачувано је { $n } упита у { $folder }.
}
ui-misc-prompts-not-text = { $name } није текстуална датотека. За PDF прво копирајте текст у .txt датотеку.
ui-misc-prompts-file-empty = { $name } је празна.
ui-misc-run-progress-base = { $done } урађено · { $open } преостало
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 понављање)
   *[other] { $base } ({ $n } понављања)
}
ui-misc-clock-one-min = Преостао је један минут
ui-misc-clock-ten-sec = Преостало је десет секунди
ui-misc-clock-time-used = Утрошено време { $time }
ui-misc-run-time-line = { $pacing }, утрошено { $used }
ui-misc-run-time-line-rate = { $pacing }, утрошено { $used }, { $rate } одговора у минути
ui-misc-contrast-range-error = Изаберите од { $lo } до { $hi } ставки за вежбу разликовања.
ui-misc-contrast-saved = Разлика је сачувана у { $targets }.
ui-misc-focus-break-over = Пауза је завршена.
ui-misc-focus-recorded = Блок фокуса од { $minutes } мин забележен; данас { $today } мин.
ui-misc-focus-recorded-towards = Блок фокуса од { $minutes } мин забележен за "{ $title }"; данас { $today } мин.
ui-misc-focus-record-failed = Није могуће забележити блок фокуса: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Сесија фокуса од { $n } минута.
   *[other] Сесија фокуса од { $n } минута.
}
ui-misc-tutorial-step-1-title = Направите шпил
ui-misc-tutorial-step-1-text = Шпил држи оно што учите за један предмет. Притисните "+ Направи" на горњој траци, изаберите Шпил као врсту, дајте му назив и направите га.
ui-misc-tutorial-step-2-title = Направите картицу
ui-misc-tutorial-step-2-text = Поново притисните "+ Направи", оставите Картица као врсту, изаберите свој шпил као надређени и напишите питање на предњој страни а одговор на полеђини.
ui-misc-tutorial-step-3-title = Вежбајте је
ui-misc-tutorial-step-3-text = Изаберите свој шпил, покрените вежбање, притисните Размакницу да видите одговор и оцените од 1 до 4 колико сте је знали.
ui-misc-tutorial-step-4-title = Планирајте сесију
ui-misc-tutorial-step-4-text = Изаберите дан у календару и додајте сесију учења за свој шпил како би вас StudyFrog подсетио.
ui-misc-run-compare-failed = Ваш одговор није могуће упоредити: { $error }
ui-misc-run-exam-compare-failed = Одговор није могуће упоредити; рачуна се као 0: { $error }
ui-misc-run-rerate-failed = Оцену није могуће променити: { $error }
ui-misc-run-format-fit-failed = Поређење формата није могуће прочитати: { $error }
ui-misc-run-save-step-failed = Ваш напредак није могуће сачувати: { $error }
ui-misc-run-start-failed = Покретање није успело: { $error }
ui-misc-run-load-item-failed = Ставку није могуће учитати: { $error }
ui-misc-run-item-unloaded = (ову ставку није било могуће учитати: { $error })
ui-misc-search-failed = Претрага није успела: { $error }
ui-misc-console-exported = Дневник конзоле записан је у { $path }.
ui-misc-console-export-failed = Дневник конзоле није могуће записати: { $error }
ui-misc-jobs-load-failed = Послове није могуће прочитати: { $error }
ui-misc-jobs-saved = Сачувано. Нова подешавања важе од следећег покретања.
ui-misc-jobs-need-name-script = Нови посао захтева назив и скрипту.
ui-misc-jobs-duplicate = Посао под називом { $name } већ постоји.
ui-misc-jobs-added = Додато. Поставите његов распоред или догађаје, затим сачувајте.
ui-misc-help-need-vault = Прво отворите трезор: ваше сопствене странице помоћи чувају се у њему.
ui-misc-help-default-page-name = Моја страница
ui-misc-help-fallback-title = Страница
ui-misc-help-copy-name = { $title } (моја копија)
ui-misc-help-saved = Сачувано "{ $name }".
ui-misc-help-deleted = Страница је обрисана.
ui-misc-help-delete-failed = Страницу није могуће обрисати: { $error }
ui-misc-help-unknown-link = Ниједна страница помоћи се не зове "{ $target }".
ui-misc-help-load-failed = Ваше странице помоћи није могуће прочитати: { $error }
ui-misc-poll-failed = Провера трезора није успела: { $error }
ui-misc-studio-opened = Отворено { $path }
ui-misc-studio-open-failed = Није успело отварање { $path }: { $error }
ui-misc-studio-saved = Скрипта сачувана у { $path }
ui-misc-studio-save-failed = Није успело чување скрипте: { $error }
ui-misc-studio-result = Резултат: { $value }
ui-misc-studio-error = Грешка скрипте: { $error }
ui-misc-jobs-reading = Читање послова…
ui-misc-console-cut = … (одсечено)
ui-misc-console-script-finished = завршено
ui-misc-console-script-timeout = прекорачио је временско ограничење
ui-misc-console-script-failed = није успео (излазни код { $code })
ui-misc-console-script-line = скрипта { $job } { $how }
ui-misc-choice-no-item = стигла је порука избора без ставке избора
ui-misc-choice-already-answered = на избор је већ одговорено
ui-misc-choice-bad-options = изабране опције не одговарају ставци
ui-misc-choice-bad-option-num = опција { $number } није на картици
ui-misc-choice-nothing-chosen = затражено је слање без ичега изабраног
ui-misc-nav-need-vault = екран { $screen } захтева отворен трезор
ui-misc-console-script-started = покренуто { $job }; излаз следи након завршетка
ui-misc-jobs-access-read = читање
ui-misc-jobs-access-write = писање
ui-misc-jobs-access-destructive = деструктиван
ui-misc-canvas-badge-card = КАРТИЦА
ui-misc-canvas-badge-note = БЕЛЕШКА
ui-misc-canvas-badge-text = ТЕКСТ
