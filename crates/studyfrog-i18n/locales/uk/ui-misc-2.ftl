# Draft translation (uk), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (без назви)
ui-misc-grade-choice-line = Ваша відповідь набрала { $pct } % ({ $rule }). Пропонована оцінка: { $rating }.
ui-misc-console-script-text-a11y = Текст скрипту
ui-misc-console-error-end = у кінці
ui-misc-console-error-line = рядок { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }с  { $text }
ui-misc-console-line-command = { $time }с  › { $text }
ui-misc-console-line-error = { $time }с  помилка: { $text }
ui-misc-console-line-event = { $time }с  подія { $text }
ui-misc-console-line-script = { $time }с  + { $text }
ui-misc-console-line-stdout = { $time }с  stdout: { $text }
ui-misc-console-line-stderr = { $time }с  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Збережено { $n } підказку до { $folder }.
   *[other] Збережено підказок ({ $n }) до { $folder }.
}
ui-misc-prompts-not-text = { $name } не є текстовим файлом. Для PDF спочатку скопіюйте його текст у файл .txt.
ui-misc-prompts-file-empty = { $name } порожній.
ui-misc-run-progress-base = { $done } зроблено · { $open } залишилося
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 повтор)
   *[other] { $base } (повторів: { $n })
}
ui-misc-clock-one-min = Залишилася одна хвилина
ui-misc-clock-ten-sec = Залишилося десять секунд
ui-misc-clock-time-used = Витрачено часу { $time }
ui-misc-run-time-line = { $pacing }, витрачено { $used }
ui-misc-run-time-line-rate = { $pacing }, витрачено { $used }, { $rate } відповідей за хвилину
ui-misc-contrast-range-error = Виберіть від { $lo } до { $hi } елементів для контрастної вправи.
ui-misc-contrast-saved = Відмінність збережено в { $targets }.
ui-misc-focus-break-over = Перерва закінчилася.
ui-misc-focus-recorded = Блок фокусування { $minutes } хв записано; сьогодні { $today } хв.
ui-misc-focus-recorded-towards = Блок фокусування { $minutes } хв записано для «{ $title }»; сьогодні { $today } хв.
ui-misc-focus-record-failed = Не вдалося записати блок фокусування: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Сеанс фокусування: { $n } хвилина.
   *[other] Сеанс фокусування: { $n } хв.
}
ui-misc-tutorial-step-1-title = Створіть колоду
ui-misc-tutorial-step-1-text = Колода зберігає те, що ви вивчаєте з одного предмета. Натисніть «+ Створити» на верхній панелі, виберіть тип «Колода», дайте їй назву й створіть.
ui-misc-tutorial-step-2-title = Створіть картку
ui-misc-tutorial-step-2-text = Натисніть «+ Створити» ще раз, залиште тип «Картка», виберіть свою колоду як батьківську й напишіть запитання на лицьовій стороні та відповідь на звороті.
ui-misc-tutorial-step-3-title = Повторіть її
ui-misc-tutorial-step-3-text = Виберіть колоду, почніть повторення, натисніть Пробіл, щоб побачити відповідь, і оцініть від 1 до 4, наскільки добре ви її знали.
ui-misc-tutorial-step-4-title = Заплануйте сеанс
ui-misc-tutorial-step-4-text = Виберіть день у календарі й додайте навчальний сеанс для вашої колоди, щоб StudyFrog нагадав вам.
ui-misc-run-compare-failed = Не вдалося порівняти вашу відповідь: { $error }
ui-misc-run-exam-compare-failed = Не вдалося порівняти відповідь; зараховується 0: { $error }
ui-misc-run-rerate-failed = Не вдалося змінити оцінку: { $error }
ui-misc-run-format-fit-failed = Не вдалося прочитати порівняння форматів: { $error }
ui-misc-run-save-step-failed = Не вдалося зберегти ваш поступ: { $error }
ui-misc-run-start-failed = Не вдалося запустити сеанс: { $error }
ui-misc-run-load-item-failed = Не вдалося завантажити елемент: { $error }
ui-misc-run-item-unloaded = (цей елемент не вдалося завантажити: { $error })
ui-misc-search-failed = Помилка пошуку: { $error }
ui-misc-console-exported = Журнал консолі записано до { $path }.
ui-misc-console-export-failed = Не вдалося записати журнал консолі: { $error }
ui-misc-jobs-load-failed = Не вдалося прочитати завдання: { $error }
ui-misc-jobs-saved = Збережено. Нові налаштування набудуть чинності з наступного запуску.
ui-misc-jobs-need-name-script = Новому завданню потрібні назва і скрипт.
ui-misc-jobs-duplicate = Завдання з назвою { $name } уже існує.
ui-misc-jobs-added = Додано. Налаштуйте розклад або події, потім збережіть.
ui-misc-help-need-vault = Спочатку відкрийте сховище: ваші власні сторінки довідки зберігаються в ньому.
ui-misc-help-default-page-name = Моя сторінка
ui-misc-help-fallback-title = Сторінка
ui-misc-help-copy-name = { $title } (моя копія)
ui-misc-help-saved = Збережено «{ $name }».
ui-misc-help-deleted = Сторінку видалено.
ui-misc-help-delete-failed = Не вдалося видалити сторінку: { $error }
ui-misc-help-unknown-link = Немає сторінки довідки з назвою «{ $target }».
ui-misc-help-load-failed = Не вдалося прочитати ваші сторінки довідки: { $error }
ui-misc-poll-failed = Перевірка сховища не вдалася: { $error }
ui-misc-studio-opened = Відкрито { $path }
ui-misc-studio-open-failed = Не вдалося відкрити { $path }: { $error }
ui-misc-studio-saved = Скрипт збережено до { $path }
ui-misc-studio-save-failed = Не вдалося зберегти скрипт: { $error }
ui-misc-studio-result = Результат: { $value }
ui-misc-studio-error = Помилка скрипту: { $error }
ui-misc-jobs-reading = Читання завдань…
ui-misc-console-cut = … (обрізано)
ui-misc-console-script-finished = завершено
ui-misc-console-script-timeout = перевищив час очікування
ui-misc-console-script-failed = не вдався (код виходу { $code })
ui-misc-console-script-line = скрипт { $job } { $how }
ui-misc-choice-no-item = надійшло повідомлення вибору без елемента вибору
ui-misc-choice-already-answered = на вибір уже дано відповідь
ui-misc-choice-bad-options = вибрані варіанти не підходять до елемента
ui-misc-choice-bad-option-num = варіанта { $number } немає на картці
ui-misc-choice-nothing-chosen = надіслано запит без жодного вибору
ui-misc-nav-need-vault = екрану { $screen } потрібне відкрите сховище
ui-misc-console-script-started = запущено { $job }; вивід з'явиться після завершення
ui-misc-jobs-access-read = читання
ui-misc-jobs-access-write = запис
ui-misc-jobs-access-destructive = руйнівний
ui-misc-canvas-badge-card = КАРТКА
ui-misc-canvas-badge-note = НОТАТКА
ui-misc-canvas-badge-text = ТЕКСТ
