# Draft translation (ru), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = Таблица: столбцы на строки тела
ui-editor-macro-toc-help = Оглавление заметки
ui-editor-macro-code-help = Блок кода с указанием языка
ui-editor-macro-quote-help = Цитата
ui-editor-macro-image-help = Выбрать изображение для добавления
ui-editor-macro-color-help = Цветной текст
ui-editor-macro-rule-help = Горизонтальная разделительная линия (---)
ui-editor-macro-header-help = Заголовок раздела с уровнем
ui-editor-macro-h-help = Сокращение заголовка
ui-editor-macro-arrow-right-help = Стрелка вправо (->)
ui-editor-macro-arrow-right-short-help = Сокращение стрелки вправо
ui-editor-macro-arrow-left-help = Стрелка влево (<-)
ui-editor-macro-arrow-left-short-help = Сокращение стрелки влево
ui-editor-macro-hide-help = Скрытый блок ответа
ui-editor-macro-spoiler-help = Сворачиваемый спойлер
ui-editor-macro-panel-help = Блок примечания или предупреждения
ui-editor-macro-callout-help = Выделенный блок
ui-editor-macro-link-help = Шаблон ссылки Markdown
ui-editor-macro-bold-help = Полужирный текст (**text**)
ui-editor-macro-b-help = Сокращение полужирного текста
ui-editor-macro-italic-help = Курсив (*text*)
ui-editor-macro-i-help = Сокращение курсива
ui-editor-macro-graph-help = Шаблон блок-схемы Mermaid
ui-editor-link-missing = Нет элемента с названием «{ $target }».
ui-editor-link-failed = Не удалось перейти по ссылке: { $error }
ui-editor-open-failed = Не удалось открыть: { $error }
ui-editor-format-fit-failed = Не удалось прочитать соответствие формата: { $error }
ui-editor-backlinks-failed = Не удалось найти ссылки: { $error }
ui-editor-graph-load-failed = Не удалось загрузить граф: { $error }
ui-editor-learn-need-save-report = Сохраните режим, прежде чем читать его отчёт.
ui-editor-learn-report-failed = Не удалось прочитать отчёт: { $error }
ui-editor-learn-list-failed = Не удалось получить список режимов: { $error }
ui-editor-learn-open-failed = Не удалось открыть режим: { $error }
ui-editor-learn-fix-first = Не сохранено: сначала исправьте пункты ниже.
ui-editor-learn-need-save-run = Сохраните режим, прежде чем запускать его.
ui-editor-canvas-new-note-label = Новая заметка
ui-editor-canvas-parse-failed = { $path } не удаётся прочитать, поэтому он не был изменён: { $error }
ui-editor-canvas-undo-plain = Холст изменён
ui-editor-canvas-undo-stack = Холст колоды { $stack } изменён
ui-editor-canvas-save-failed = Не удалось сохранить холст колоды { $stack }: { $error }. Макет сохранён; при следующей правке будет выполнена повторная попытка.
ui-editor-canvas-node-fallback = Узел { $id }
ui-editor-canvas-preview-type = **Тип**: { $kind }
ui-editor-canvas-preview-item-id = **ID элемента**: `{ $item_id }`
ui-editor-canvas-preview-pos = **Позиция**: ({ $x }, { $y })
ui-editor-val-empty-title = заголовок не должен быть пустым
ui-editor-val-field-title = заголовок
ui-editor-val-field-desc = описание
ui-editor-val-single-line = { $what } должен быть одной строкой без управляющих символов
ui-editor-val-field-tag = тег
ui-editor-conflict-flush = Файл был изменён вне StudyFrog. Сначала выберите «Перезагрузить с диска» или «Оставить моё».
ui-editor-learn-need-name = дайте режиму название
ui-editor-learn-need-start = в графе нет начального узла
ui-editor-learn-report-runs = { $n ->
    [one] { $n } проход
   *[other] { $n } проходов
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } элемент
   *[other] { $n } элементов
}
ui-editor-learn-report-counts = { $runs } ({ $finished } завершено), достигнуто { $items }.
