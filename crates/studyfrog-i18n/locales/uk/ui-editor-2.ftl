# Draft translation (uk), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = Таблиця: стовпці на рядки тіла
ui-editor-macro-toc-help = Зміст нотатки
ui-editor-macro-code-help = Блок коду із зазначенням мови
ui-editor-macro-quote-help = Цитата
ui-editor-macro-image-help = Вибрати зображення для додавання
ui-editor-macro-color-help = Кольоровий текст
ui-editor-macro-rule-help = Горизонтальна роздільна лінія (---)
ui-editor-macro-header-help = Заголовок розділу з рівнем
ui-editor-macro-h-help = Скорочення заголовка
ui-editor-macro-arrow-right-help = Стрілка праворуч (->)
ui-editor-macro-arrow-right-short-help = Скорочення стрілки праворуч
ui-editor-macro-arrow-left-help = Стрілка ліворуч (<-)
ui-editor-macro-arrow-left-short-help = Скорочення стрілки ліворуч
ui-editor-macro-hide-help = Прихований блок відповіді
ui-editor-macro-spoiler-help = Згортаний спойлер
ui-editor-macro-panel-help = Блок примітки або попередження
ui-editor-macro-callout-help = Виділений блок
ui-editor-macro-link-help = Шаблон посилання Markdown
ui-editor-macro-bold-help = Жирний текст (**text**)
ui-editor-macro-b-help = Скорочення жирного тексту
ui-editor-macro-italic-help = Курсив (*text*)
ui-editor-macro-i-help = Скорочення курсиву
ui-editor-macro-graph-help = Шаблон блок-схеми Mermaid
ui-editor-link-missing = Жоден елемент не має назви «{ $target }».
ui-editor-link-failed = Не вдалося перейти за посиланням: { $error }
ui-editor-open-failed = Не вдалося відкрити: { $error }
ui-editor-format-fit-failed = Не вдалося прочитати відповідність формату: { $error }
ui-editor-backlinks-failed = Не вдалося знайти посилання: { $error }
ui-editor-graph-load-failed = Не вдалося завантажити граф: { $error }
ui-editor-learn-need-save-report = Збережіть режим, перш ніж можна буде прочитати його звіт.
ui-editor-learn-report-failed = Не вдалося прочитати звіт: { $error }
ui-editor-learn-list-failed = Не вдалося переглянути список режимів: { $error }
ui-editor-learn-open-failed = Не вдалося відкрити режим: { $error }
ui-editor-learn-fix-first = Не збережено: спочатку виправте пункти нижче.
ui-editor-learn-need-save-run = Збережіть режим, перш ніж його можна буде запустити.
ui-editor-canvas-new-note-label = Нова нотатка
ui-editor-canvas-parse-failed = { $path } неможливо прочитати, тому його не змінено: { $error }
ui-editor-canvas-undo-plain = Полотно змінено
ui-editor-canvas-undo-stack = Полотно колоди { $stack } змінено
ui-editor-canvas-save-failed = Не вдалося зберегти полотно колоди { $stack }: { $error }. Макет збережено; наступне редагування спробує знову.
ui-editor-canvas-node-fallback = Вузол { $id }
ui-editor-canvas-preview-type = **Тип**: { $kind }
ui-editor-canvas-preview-item-id = **ID елемента**: `{ $item_id }`
ui-editor-canvas-preview-pos = **Позиція**: ({ $x }, { $y })
ui-editor-val-empty-title = назва не повинна бути порожньою
ui-editor-val-field-title = назва
ui-editor-val-field-desc = опис
ui-editor-val-single-line = { $what } має бути одним рядком без керуючих символів
ui-editor-val-field-tag = тег
ui-editor-conflict-flush = Файл змінено поза StudyFrog. Спочатку скористайтеся «Перезавантажити з диска» або «Залишити моє».
ui-editor-learn-need-name = дайте режиму назву
ui-editor-learn-need-start = граф не має початкового вузла
ui-editor-learn-report-runs = { $n ->
    [one] { $n } прохід
   *[other] { $n } проходів
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } елемент
   *[other] { $n } елементів
}
ui-editor-learn-report-counts = { $runs } ({ $finished } завершено), досягнуто { $items }.
