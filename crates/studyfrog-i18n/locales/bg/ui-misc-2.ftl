# Draft translation (bg), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (без заглавие)
ui-misc-grade-choice-line = Отговорът ви получи { $pct } % ({ $rule }). Предложена оценка: { $rating }.
ui-misc-console-script-text-a11y = Текст на скрипта
ui-misc-console-error-end = в края
ui-misc-console-error-line = ред { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }с  { $text }
ui-misc-console-line-command = { $time }с  › { $text }
ui-misc-console-line-error = { $time }с  грешка: { $text }
ui-misc-console-line-event = { $time }с  събитие { $text }
ui-misc-console-line-script = { $time }с  + { $text }
ui-misc-console-line-stdout = { $time }с  stdout: { $text }
ui-misc-console-line-stderr = { $time }с  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Запазена е { $n } подкана в { $folder }.
   *[other] Запазени са { $n } подкани в { $folder }.
}
ui-misc-prompts-not-text = { $name } не е текстов файл. За PDF първо копирайте текста му в .txt файл.
ui-misc-prompts-file-empty = { $name } е празен.
ui-misc-run-progress-base = { $done } готови · { $open } остават
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 повторение)
   *[other] { $base } ({ $n } повторения)
}
ui-misc-clock-one-min = Остава една минута
ui-misc-clock-ten-sec = Остават десет секунди
ui-misc-clock-time-used = Използвано време { $time }
ui-misc-run-time-line = { $pacing }, използвано { $used }
ui-misc-run-time-line-rate = { $pacing }, използвано { $used }, { $rate } отговора в минута
ui-misc-contrast-range-error = Изберете от { $lo } до { $hi } елемента за контрастно упражнение.
ui-misc-contrast-saved = Разграничението е запазено в { $targets }.
ui-misc-focus-break-over = Почивката приключи.
ui-misc-focus-recorded = Блок за фокус от { $minutes } мин записан; { $today } мин днес.
ui-misc-focus-recorded-towards = Блок за фокус от { $minutes } мин записан за „{ $title }“; { $today } мин днес.
ui-misc-focus-record-failed = Блокът за фокус не можа да се запише: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Сесия за фокус от { $n } минута.
   *[other] Сесия за фокус от { $n } минути.
}
ui-misc-tutorial-step-1-title = Създайте тесте
ui-misc-tutorial-step-1-text = Тестето съдържа това, което учите по един предмет. Натиснете „+ Създай“ в горната лента, изберете Тесте като тип, дайте му име и го създайте.
ui-misc-tutorial-step-2-title = Създайте карта
ui-misc-tutorial-step-2-text = Натиснете „+ Създай“ отново, оставете Карта като тип, изберете вашето тесте като родител и напишете въпрос на лицето и отговора на гърба.
ui-misc-tutorial-step-3-title = Упражнявайте я
ui-misc-tutorial-step-3-text = Изберете вашето тесте, стартирайте преговора, натиснете Интервал, за да видите отговора, и оценете от 1 до 4 колко добре сте я знаели.
ui-misc-tutorial-step-4-title = Планирайте сесия
ui-misc-tutorial-step-4-text = Изберете ден в календара и добавете учебна сесия за вашето тесте, за да ви напомни StudyFrog.
ui-misc-run-compare-failed = Отговорът ви не можа да се сравни: { $error }
ui-misc-run-exam-compare-failed = Отговор не можа да се сравни; брои се за 0: { $error }
ui-misc-run-rerate-failed = Оценката не можа да се промени: { $error }
ui-misc-run-format-fit-failed = Сравнението на формати не можа да се прочете: { $error }
ui-misc-run-save-step-failed = Напредъкът ви не можа да се запази: { $error }
ui-misc-run-start-failed = Сесията не можа да се стартира: { $error }
ui-misc-run-load-item-failed = Елемент не можа да се зареди: { $error }
ui-misc-run-item-unloaded = (този елемент не можа да се зареди: { $error })
ui-misc-search-failed = Търсенето не успя: { $error }
ui-misc-console-exported = Дневникът на конзолата беше записан в { $path }.
ui-misc-console-export-failed = Дневникът на конзолата не можа да се запише: { $error }
ui-misc-jobs-load-failed = Задачите не можаха да се прочетат: { $error }
ui-misc-jobs-saved = Запазено. Новите настройки влизат в сила от следващото изпълнение.
ui-misc-jobs-need-name-script = Новата задача се нуждае от име и скрипт.
ui-misc-jobs-duplicate = Вече съществува задача с име { $name }.
ui-misc-jobs-added = Добавено. Задайте графика или събитията, след което запазете.
ui-misc-help-need-vault = Първо отворете хранилище: вашите собствени помощни страници се пазят в него.
ui-misc-help-default-page-name = Моята страница
ui-misc-help-fallback-title = Страница
ui-misc-help-copy-name = { $title } (мое копие)
ui-misc-help-saved = Запазено „{ $name }“.
ui-misc-help-deleted = Страницата беше изтрита.
ui-misc-help-delete-failed = Страницата не можа да се изтрие: { $error }
ui-misc-help-unknown-link = Няма помощна страница с име „{ $target }“.
ui-misc-help-load-failed = Вашите помощни страници не можаха да се прочетат: { $error }
ui-misc-poll-failed = Проверката на хранилището не успя: { $error }
ui-misc-studio-opened = Отворено { $path }
ui-misc-studio-open-failed = Неуспешно отваряне на { $path }: { $error }
ui-misc-studio-saved = Скриптът е запазен в { $path }
ui-misc-studio-save-failed = Неуспешно запазване на скрипта: { $error }
ui-misc-studio-result = Резултат: { $value }
ui-misc-studio-error = Грешка в скрипта: { $error }
ui-misc-jobs-reading = Четене на задачите…
ui-misc-console-cut = … (отрязано)
ui-misc-console-script-finished = завърши
ui-misc-console-script-timeout = надвиши времето си за изчакване
ui-misc-console-script-failed = се провали (изходен код { $code })
ui-misc-console-script-line = скрипт { $job } { $how }
ui-misc-choice-no-item = пристигна съобщение за избор без елемент за избор
ui-misc-choice-already-answered = на избора вече е отговорено
ui-misc-choice-bad-options = избраните опции не отговарят на елемента
ui-misc-choice-bad-option-num = опция { $number } не е на картата
ui-misc-choice-nothing-chosen = поискано е изпращане без нищо избрано
ui-misc-nav-need-vault = екранът { $screen } изисква отворен трезор
ui-misc-console-script-started = стартира { $job }; изходът му ще се появи след приключване
ui-misc-jobs-access-read = четене
ui-misc-jobs-access-write = писане
ui-misc-jobs-access-destructive = разрушителен
ui-misc-canvas-badge-card = КАРТА
ui-misc-canvas-badge-note = БЕЛЕЖКА
ui-misc-canvas-badge-text = ТЕКСТ
