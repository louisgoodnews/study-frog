# Draft translation (sr), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = Табела: колоне пута редови тела
ui-editor-macro-toc-help = Садржај белешке
ui-editor-macro-code-help = Блок кода са језиком
ui-editor-macro-quote-help = Цитат
ui-editor-macro-image-help = Изабери слику за додавање
ui-editor-macro-color-help = Обојени текст
ui-editor-macro-rule-help = Водоравна линија раздвајања (---)
ui-editor-macro-header-help = Наслов одељка са нивоом
ui-editor-macro-h-help = Скраћеница наслова
ui-editor-macro-arrow-right-help = Стрелица удесно (->)
ui-editor-macro-arrow-right-short-help = Скраћеница стрелице удесно
ui-editor-macro-arrow-left-help = Стрелица улево (<-)
ui-editor-macro-arrow-left-short-help = Скраћеница стрелице улево
ui-editor-macro-hide-help = Скривена фиока за одговор
ui-editor-macro-spoiler-help = Склопиви спојлер
ui-editor-macro-panel-help = Блок напомене или упозорења
ui-editor-macro-callout-help = Истакнути блок
ui-editor-macro-link-help = Шаблон Markdown везе
ui-editor-macro-bold-help = Подебљани текст (**text**)
ui-editor-macro-b-help = Скраћеница подебљаног текста
ui-editor-macro-italic-help = Курзивни текст (*text*)
ui-editor-macro-i-help = Скраћеница курзивног текста
ui-editor-macro-graph-help = Шаблон Mermaid дијаграма тока
ui-editor-link-missing = Ниједна ставка нема наслов "{ $target }".
ui-editor-link-failed = Није могуће пратити везу: { $error }
ui-editor-open-failed = Није могуће отворити: { $error }
ui-editor-format-fit-failed = Није могуће прочитати прикладност формата: { $error }
ui-editor-backlinks-failed = Није могуће пронаћи везе: { $error }
ui-editor-graph-load-failed = Граф није могуће учитати: { $error }
ui-editor-learn-need-save-report = Сачувајте режим пре него што се његов извештај може прочитати.
ui-editor-learn-report-failed = Извештај није могуће прочитати: { $error }
ui-editor-learn-list-failed = Режиме није могуће навести: { $error }
ui-editor-learn-open-failed = Режим није могуће отворити: { $error }
ui-editor-learn-fix-first = Није сачувано: прво поправите ставке наведене испод.
ui-editor-learn-need-save-run = Сачувајте режим пре него што се може покренути.
ui-editor-canvas-new-note-label = Нова белешка
ui-editor-canvas-parse-failed = { $path } не може да се прочита, па није измењен: { $error }
ui-editor-canvas-undo-plain = Платно је измењено
ui-editor-canvas-undo-stack = Платно шпила { $stack } је измењено
ui-editor-canvas-save-failed = Платно шпила { $stack } није могло да се сачува: { $error }. Распоред је задржан; следећа измена ће покушати поново.
ui-editor-canvas-node-fallback = Чвор { $id }
ui-editor-canvas-preview-type = **Тип**: { $kind }
ui-editor-canvas-preview-item-id = **ID ставке**: `{ $item_id }`
ui-editor-canvas-preview-pos = **Положај**: ({ $x }, { $y })
ui-editor-val-empty-title = наслов не сме бити празан
ui-editor-val-field-title = наслов
ui-editor-val-field-desc = опис
ui-editor-val-single-line = { $what } мора бити један ред без контролних знакова
ui-editor-val-field-tag = ознака
ui-editor-conflict-flush = Датотека је измењена ван StudyFrog-а. Прво користите Поново учитај са диска или Задржи моје.
ui-editor-learn-need-name = дајте режиму назив
ui-editor-learn-need-start = граф нема почетни чвор
ui-editor-learn-report-runs = { $n ->
    [one] { $n } пролаз
   *[other] { $n } пролаза
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } ставка
   *[other] { $n } ставки
}
ui-editor-learn-report-counts = { $runs } ({ $finished } завршено), достигнуто { $items }.
