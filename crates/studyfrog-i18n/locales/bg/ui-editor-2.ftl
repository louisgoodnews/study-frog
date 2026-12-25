# Draft translation (bg), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = Таблица: колони по редове
ui-editor-macro-toc-help = Съдържание на бележката
ui-editor-macro-code-help = Блок код с език
ui-editor-macro-quote-help = Цитат
ui-editor-macro-image-help = Изберете изображение за добавяне
ui-editor-macro-color-help = Цветен текст
ui-editor-macro-rule-help = Хоризонтална разделителна линия (---)
ui-editor-macro-header-help = Заглавие на раздел с ниво
ui-editor-macro-h-help = Съкращение за заглавие
ui-editor-macro-arrow-right-help = Стрелка надясно (->)
ui-editor-macro-arrow-right-short-help = Съкращение за стрелка надясно
ui-editor-macro-arrow-left-help = Стрелка наляво (<-)
ui-editor-macro-arrow-left-short-help = Съкращение за стрелка наляво
ui-editor-macro-hide-help = Скрито чекмедже с отговор
ui-editor-macro-spoiler-help = Сгъваем спойлер
ui-editor-macro-panel-help = Блок за бележка или предупреждение
ui-editor-macro-callout-help = Акцентен блок
ui-editor-macro-link-help = Шаблон за Markdown връзка
ui-editor-macro-bold-help = Удебелен текст (**text**)
ui-editor-macro-b-help = Съкращение за удебелен текст
ui-editor-macro-italic-help = Курсивен текст (*text*)
ui-editor-macro-i-help = Съкращение за курсивен текст
ui-editor-macro-graph-help = Шаблон за блок-схема Mermaid
ui-editor-link-missing = Няма елемент със заглавие „{ $target }“.
ui-editor-link-failed = Връзката не можа да се последва: { $error }
ui-editor-open-failed = Не можа да се отвори: { $error }
ui-editor-format-fit-failed = Съвместимостта на формата не можа да се прочете: { $error }
ui-editor-backlinks-failed = Не можаха да се намерят връзки: { $error }
ui-editor-graph-load-failed = Графът не можа да се зареди: { $error }
ui-editor-learn-need-save-report = Запазете режима, преди да може да се прочете отчетът му.
ui-editor-learn-report-failed = Отчетът не можа да се прочете: { $error }
ui-editor-learn-list-failed = Режимите не можаха да се изброят: { $error }
ui-editor-learn-open-failed = Режимът не можа да се отвори: { $error }
ui-editor-learn-fix-first = Не е запазено: първо поправете точките по-долу.
ui-editor-learn-need-save-run = Запазете режима, преди да може да се стартира.
ui-editor-canvas-new-note-label = Нова бележка
ui-editor-canvas-parse-failed = { $path } не може да се прочете, затова не беше променен: { $error }
ui-editor-canvas-undo-plain = Платното е променено
ui-editor-canvas-undo-stack = Платното на { $stack } е променено
ui-editor-canvas-save-failed = Платното на { $stack } не можа да се запази: { $error }. Подредбата е запазена; следващата редакция ще опита отново.
ui-editor-canvas-node-fallback = Възел { $id }
ui-editor-canvas-preview-type = **Тип**: { $kind }
ui-editor-canvas-preview-item-id = **ID на елемент**: `{ $item_id }`
ui-editor-canvas-preview-pos = **Позиция**: ({ $x }, { $y })
ui-editor-val-empty-title = заглавието не трябва да е празно
ui-editor-val-field-title = заглавието
ui-editor-val-field-desc = описанието
ui-editor-val-single-line = { $what } трябва да е един ред без контролни знаци
ui-editor-val-field-tag = етикет
ui-editor-conflict-flush = Файлът е променен извън StudyFrog. Първо използвайте Презареди от диска или Запази моето.
ui-editor-learn-need-name = дайте име на режима
ui-editor-learn-need-start = графът няма начален възел
ui-editor-learn-report-runs = { $n ->
    [one] { $n } преминаване
   *[other] { $n } преминавания
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } елемент
   *[other] { $n } елемента
}
ui-editor-learn-report-counts = { $runs } ({ $finished } завършени), достигнати { $items }.
