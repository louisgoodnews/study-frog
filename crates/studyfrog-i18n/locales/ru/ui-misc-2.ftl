# Draft translation (ru), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (без названия)
ui-misc-grade-choice-line = Ваш ответ набрал { $pct } % ({ $rule }). Предлагаемая оценка: { $rating }.
ui-misc-console-script-text-a11y = Текст скрипта
ui-misc-console-error-end = в конце
ui-misc-console-error-line = строка { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }с  { $text }
ui-misc-console-line-command = { $time }с  › { $text }
ui-misc-console-line-error = { $time }с  ошибка: { $text }
ui-misc-console-line-event = { $time }с  событие { $text }
ui-misc-console-line-script = { $time }с  + { $text }
ui-misc-console-line-stdout = { $time }с  stdout: { $text }
ui-misc-console-line-stderr = { $time }с  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Сохранена { $n } подсказка в { $folder }.
   *[other] Сохранено подсказок ({ $n }) в { $folder }.
}
ui-misc-prompts-not-text = { $name } не является текстовым файлом. Для PDF сначала скопируйте его текст в файл .txt.
ui-misc-prompts-file-empty = { $name } пуст.
ui-misc-run-progress-base = { $done } готово · { $open } осталось
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 повтор)
   *[other] { $base } (повторов: { $n })
}
ui-misc-clock-one-min = Осталась одна минута
ui-misc-clock-ten-sec = Осталось десять секунд
ui-misc-clock-time-used = Затрачено времени { $time }
ui-misc-run-time-line = { $pacing }, затрачено { $used }
ui-misc-run-time-line-rate = { $pacing }, затрачено { $used }, { $rate } ответов в минуту
ui-misc-contrast-range-error = Выберите от { $lo } до { $hi } элементов для контрастной тренировки.
ui-misc-contrast-saved = Различие сохранено в { $targets }.
ui-misc-focus-break-over = Перерыв окончен.
ui-misc-focus-recorded = Блок фокусировки { $minutes } мин записан; сегодня { $today } мин.
ui-misc-focus-recorded-towards = Блок фокусировки { $minutes } мин записан для «{ $title }»; сегодня { $today } мин.
ui-misc-focus-record-failed = Не удалось записать блок фокусировки: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Сеанс фокусировки: { $n } минута.
   *[other] Сеанс фокусировки: { $n } мин.
}
ui-misc-tutorial-step-1-title = Создайте колоду
ui-misc-tutorial-step-1-text = Колода хранит то, что вы изучаете по одному предмету. Нажмите «+ Создать» на верхней панели, выберите тип «Колода», дайте ей название и создайте.
ui-misc-tutorial-step-2-title = Создайте карточку
ui-misc-tutorial-step-2-text = Снова нажмите «+ Создать», оставьте тип «Карточка», выберите свою колоду в качестве родителя и напишите вопрос на лицевой стороне и ответ на обороте.
ui-misc-tutorial-step-3-title = Повторите её
ui-misc-tutorial-step-3-text = Выберите колоду, начните повторение, нажмите Пробел, чтобы увидеть ответ, и оцените от 1 до 4, насколько хорошо вы его знали.
ui-misc-tutorial-step-4-title = Запланируйте сеанс
ui-misc-tutorial-step-4-text = Выберите день в календаре и добавьте учебный сеанс для вашей колоды, чтобы StudyFrog напомнил вам.
ui-misc-run-compare-failed = Не удалось сравнить ваш ответ: { $error }
ui-misc-run-exam-compare-failed = Не удалось сравнить ответ; засчитано как 0: { $error }
ui-misc-run-rerate-failed = Не удалось изменить оценку: { $error }
ui-misc-run-format-fit-failed = Не удалось прочитать сравнение форматов: { $error }
ui-misc-run-save-step-failed = Не удалось сохранить ваш прогресс: { $error }
ui-misc-run-start-failed = Не удалось запустить сеанс: { $error }
ui-misc-run-load-item-failed = Не удалось загрузить элемент: { $error }
ui-misc-run-item-unloaded = (не удалось загрузить этот элемент: { $error })
ui-misc-search-failed = Ошибка поиска: { $error }
ui-misc-console-exported = Журнал консоли записан в { $path }.
ui-misc-console-export-failed = Не удалось записать журнал консоли: { $error }
ui-misc-jobs-load-failed = Не удалось прочитать задания: { $error }
ui-misc-jobs-saved = Сохранено. Новые настройки вступят в силу со следующего запуска.
ui-misc-jobs-need-name-script = Новому заданию нужны название и скрипт.
ui-misc-jobs-duplicate = Задание с названием { $name } уже существует.
ui-misc-jobs-added = Добавлено. Настройте расписание или события, затем сохраните.
ui-misc-help-need-vault = Сначала откройте хранилище: ваши собственные страницы справки хранятся в нём.
ui-misc-help-default-page-name = Моя страница
ui-misc-help-fallback-title = Страница
ui-misc-help-copy-name = { $title } (моя копия)
ui-misc-help-saved = Сохранено: «{ $name }».
ui-misc-help-deleted = Страница удалена.
ui-misc-help-delete-failed = Не удалось удалить страницу: { $error }
ui-misc-help-unknown-link = Нет страницы справки с названием «{ $target }».
ui-misc-help-load-failed = Не удалось прочитать ваши страницы справки: { $error }
ui-misc-poll-failed = Проверка хранилища не удалась: { $error }
ui-misc-studio-opened = Открыт { $path }
ui-misc-studio-open-failed = Не удалось открыть { $path }: { $error }
ui-misc-studio-saved = Скрипт сохранён в { $path }
ui-misc-studio-save-failed = Не удалось сохранить скрипт: { $error }
ui-misc-studio-result = Результат: { $value }
ui-misc-studio-error = Ошибка скрипта: { $error }
ui-misc-jobs-reading = Чтение заданий…
ui-misc-console-cut = … (обрезано)
ui-misc-console-script-finished = завершён
ui-misc-console-script-timeout = превысил время ожидания
ui-misc-console-script-failed = завершился ошибкой (код выхода { $code })
ui-misc-console-script-line = скрипт { $job } { $how }
ui-misc-choice-no-item = поступило сообщение выбора без элемента выбора
ui-misc-choice-already-answered = ответ на выбор уже дан
ui-misc-choice-bad-options = выбранные варианты не подходят к элементу
ui-misc-choice-bad-option-num = вариант { $number } отсутствует на карточке
ui-misc-choice-nothing-chosen = запрошена отправка, но ничего не выбрано
ui-misc-nav-need-vault = экрану { $screen } требуется открытое хранилище
ui-misc-console-script-started = запущен { $job }; вывод появится после завершения
ui-misc-jobs-access-read = чтение
ui-misc-jobs-access-write = запись
ui-misc-jobs-access-destructive = разрушительный
ui-misc-canvas-badge-card = КАРТОЧКА
ui-misc-canvas-badge-note = ЗАМЕТКА
ui-misc-canvas-badge-text = ТЕКСТ
