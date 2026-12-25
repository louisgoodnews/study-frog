# Draft translation (ru), not yet reviewed by a native speaker. Source: locales/en/ui-folders.ftl.
folders-dialog-new-title = Новая папка
folders-dialog-create-in = Создать в: /{ $parent }
folders-dialog-folder-name-a11y = Имя папки
folders-dialog-mark-stack = Отметить как колоду
folders-dialog-create = Создать
folders-dialog-create-hint = Создаёт папку.
folders-dialog-create-a11y = Создать папку
folders-dialog-cancel-hint = Закрывает окно без внесения изменений.
folders-dialog-cancel-new-a11y = Отменить создание папки
folders-dialog-confirm-move-title = Подтвердить перемещение между колодами
folders-dialog-confirm-move-body = Перемещение { $count } элементов в «{ $title }». Это изменит их основную колоду.
folders-dialog-confirm-move-btn = Подтвердить перемещение
folders-dialog-confirm-move-hint = Перемещает элементы, как показано.
folders-dialog-confirm-move-a11y = Подтвердить перемещение
folders-dialog-cancel-move-a11y = Отменить перемещение
folders-dialog-confirm-delete-title = Подтвердить удаление
folders-dialog-confirm-delete-body = Удалить «{ $target }»? Будет удалено файлов: { $count }.
folders-dialog-delete = Удалить
folders-dialog-delete-hint = Удаляет безвозвратно после вашего подтверждения.
folders-dialog-confirm-delete-a11y = Подтвердить удаление
folders-dialog-cancel-delete-a11y = Отменить удаление
folders-move-title = Переместить «{ $src }»
folders-move-select-dest = Выберите папку назначения:
folders-move-root = / (корень)
folders-move-root-a11y = Целевая корневая папка
folders-move-folder-a11y = Целевая папка { $path }
folders-move-btn = Переместить
folders-move-btn-hint = Перемещает это в другое место.
folders-move-entry-a11y = Переместить запись
folders-move-cancel-a11y = Отменить выбор назначения
folders-headline-title = Папки
folders-count-folders = { $n ->
    [one] { $n } папка
   *[other] { $n } папки
}
folders-count-files = { $n ->
    [one] { $n } файл
   *[other] { $n } файла
}
folders-headline-counts = { $folders }, { $files }
folders-list-empty = В этой папке нет записей для отображения.
folders-col-name = Имя
folders-col-type = Тип
folders-col-size = Размер
folders-col-modified = Изменено
folders-sort-by-hint = Сортировать по: { $column }.
folders-sort-by-a11y = Сортировать по: { $column }
folders-item-count = { $n ->
    [one] { $n } элемент
   *[other] { $n } элемента
}
folders-star-hint = Добавить или убрать звёздочку у этого элемента.
folders-star-a11y = Отметить { $name }
folders-nav-back-hint = Назад к предыдущей папке.
folders-nav-back-a11y = Папка назад
folders-nav-forward-hint = Вперёд к следующей папке.
folders-nav-forward-a11y = Папка вперёд
folders-nav-up-hint = Вверх в родительскую папку.
folders-nav-up-a11y = Папка вверх
folders-breadcrumb-root-hint = Перейти в корень хранилища.
folders-breadcrumb-a11y = Путь { $name }
folders-view-grid = Сетка
folders-view-grid-a11y = Вид сеткой
folders-view-list = Список
folders-view-list-a11y = Вид списком
folders-view-tree = Дерево
folders-view-tree-a11y = Вид деревом
folders-view-switch-hint = Переключить на: { $view }.
folders-sort-order-a11y = Порядок сортировки
folders-sort-name-asc = Имя (от А до Я)
folders-sort-name-desc = Имя (от Я до А)
folders-sort-mtime-desc = Изменено (сначала новые)
folders-sort-mtime-asc = Изменено (сначала старые)
folders-sort-kind-asc = Тип (от А до Я)
folders-sort-kind-desc = Тип (от Я до А)
folders-sort-size-desc = Размер (сначала большие)
folders-sort-size-asc = Размер (сначала маленькие)
folders-filter-hint = Фильтр папки…
folders-filter-a11y = Фильтр папки
folders-new-note-btn = + Заметка
folders-new-note-hint = Начинает новую заметку.
folders-new-note-a11y = Новая заметка
folders-new-folder-btn = + Папка
folders-new-folder-hint = Создаёт новую папку.
folders-new-folder-a11y = Новая папка
folders-first-btn = Сначала папки
folders-first-hint = Показывать папки перед файлами.
folders-starred-btn = * Избранное
folders-starred-hint = Показывать только отмеченные звёздочкой.
folders-starred-a11y = Фильтр избранного
folders-expand-btn = Развернуть
folders-expand-hint = Показывает скрытую часть.
folders-expand-a11y = Развернуть всё
folders-collapse-btn = Свернуть
folders-collapse-hint = Скрывает подробности.
folders-collapse-a11y = Свернуть всё
folders-menu-unmark-stack = Превратить в обычную папку
folders-menu-unmark-stack-hint = Превращает эту колоду обратно в обычную папку.
folders-menu-mark-stack = Отметить как папку колоды
folders-menu-mark-stack-hint = Делает эту папку колодой.
folders-menu-show-items = Показать в Элементах
folders-menu-show-items-hint = Показывает это в списке элементов.
folders-menu-rename = Переименовать
folders-menu-rename-hint = Переименовывает в новое имя, которое вы введёте.
folders-menu-rename-folder-a11y = Переименовать папку
folders-menu-move-to = Переместить в…
folders-menu-move-to-hint = Перемещает в выбранную колоду или папку.
folders-menu-move-folder-a11y = Переместить папку в
folders-menu-delete-hint = Удаляет этот файл или папку после подтверждения.
folders-menu-delete-folder-a11y = Удалить папку
folders-menu-open = Открыть
folders-menu-open-hint = Открывает этот файл.
folders-menu-open-file-a11y = Открыть файл
folders-menu-rename-file-a11y = Переименовать файл
folders-menu-move-file-a11y = Переместить файл в
folders-menu-delete-file-a11y = Удалить файл
folders-tree-toggle-hint = Открывает или закрывает эту папку.
folders-tree-toggle-a11y = Переключить { $name }
folders-badge-stack = [S]
folders-badge-folder = [F]
folders-badge-pdf = [PDF]
folders-badge-image = [IMG]
folders-badge-other = [{ $ext }]
folders-tree-rename-a11y = Переименовать { $name }
library-cards-scheduler-default = { $name } (по умолчанию)
library-cards-inside-other = внутри другой колоды
library-cards-in-place = в { $place }
library-cards-count-cards = { $n } карт.
library-cards-count-notes = { $n } заметок
library-cards-count-questions = { $n } вопросов
library-cards-empty = пусто
library-cards-limits = { $scheduler } · { $new } новых / { $review } повторений в день
library-list-stacks = КОЛОДЫ
library-list-inbox = Входящие ({ $count })
library-list-all-items = Все элементы
library-list-overview = Обзор
library-list-new-stack = Новая колода…
library-list-new-stack-hint = Создаёт новую колоду и помещает в неё элементы.
library-overview-title = Все колоды
library-overview-counts = { $stacks } колод, { $items } элементов
library-overview-empty = Колод пока нет. Нажмите «Создать» или добавьте в хранилище папку с файлом _stack.md.
library-overview-inbox = Входящие: { $count } элементов вне колод
library-overview-problems = Проблемы ({ $count })
library-bulk-filters = Фильтры
library-bulk-no-filters = Сохранённых фильтров пока нет.
library-bulk-open-filter-hint = Открывает этот сохранённый фильтр.
library-bulk-remove-filter = Удалить { $name }
library-bulk-remove-filter-hint = Удаляет этот сохранённый фильтр; элементы сохраняются.
library-bulk-filter-name = Имя для этого фильтра
library-bulk-save-filter = Сохранить текущий фильтр
library-bulk-save-filter-hint = Сохраняет текущие фильтры под именем.
library-bulk-filters-hint = Показывает фильтры для списка.
library-bulk-undo = Отменить последнее изменение
library-bulk-undo-hint = Отменяет последнее изменение элементов.
library-bulk-selected = Выбрано: { $count }
library-bulk-export-pdf = Экспорт в PDF…
library-bulk-export-pdf-hint = Записывает это в выбранный файл PDF.
library-bulk-contrast = Сравнительная тренировка
library-bulk-contrast-hint = Запускает тренировку, сравнивающую два элемента.
library-bulk-clear = Снять выделение
library-bulk-clear-hint = Снимает выделение.
library-bulk-set-status = Установить статус
library-bulk-set-status-item-hint = Устанавливает статус выбранных элементов на этот.
library-bulk-set-status-hint = Устанавливает статус выбранных элементов.
library-bulk-set-priority = Установить приоритет
library-bulk-set-priority-item-hint = Устанавливает приоритет выбранных элементов на этот.
library-bulk-set-priority-hint = Устанавливает приоритет выбранных элементов.
library-bulk-set-difficulty = Установить сложность
library-bulk-set-difficulty-item-hint = Устанавливает сложность выбранных элементов на эту.
library-bulk-set-difficulty-hint = Устанавливает сложность выбранных элементов.
library-bulk-move-stack = Переместить в колоду
library-bulk-move-stack-item-hint = Перемещает выбранные элементы в эту колоду.
library-bulk-move-stack-a11y = Переместить в колоду { $title }
library-bulk-move-stack-hint = Перемещает выбранные элементы в колоду.
library-bulk-add-stack = Добавить в колоду
library-bulk-add-stack-item-hint = Добавляет выбранные элементы в эту колоду.
library-bulk-add-stack-a11y = Добавить в колоду { $title }
library-bulk-add-stack-hint = Добавляет это в колоду.
library-bulk-tag = Тег
library-bulk-add-tag = Добавить тег
library-bulk-add-tag-hint = Добавляет тег к элементу.
library-bulk-remove-tag = Удалить тег
library-bulk-remove-tag-hint = Удаляет этот тег с элемента.
library-bulk-delete-hint = Удаляет выбранные элементы после подтверждения.
library-bulk-delete-ask = { $n ->
    [one] Удалить { $n } выбранный элемент?
   *[other] Удалить выбранные элементы ({ $n })?
}
library-bulk-delete-yes = Да, удалить
library-bulk-delete-yes-hint = Удаляет безвозвратно.
library-bulk-delete-keep = Оставить
library-bulk-delete-keep-hint = Оставляет уже имеющиеся элементы.
library-keys-missing-hint = У { $count } колод и элементов ещё нет ключа (например, FLASHCARD_12)
library-keys-assign-ellipsis = Назначить ключи…
library-keys-confirm-ask = Назначить ключи { $count } колодам и элементам без ключа (STACK_1, FLASHCARD_1, NOTE_1, QUESTION_1, ...)? В каждый файл будет добавлена строка `key:`; Отмена вернёт всё обратно.
library-keys-assign = Назначить ключи
library-keys-assign-hint = Назначает ключ каждому элементу без ключа.
library-pdfs-unreadable = не удаётся прочитать
library-pdfs-pages = { $n ->
    [one] { $n } страница
   *[other] { $n } страниц
}
library-pdfs-new-name = Новое имя файла
library-pdfs-pill = pdf
library-pdfs-heading = Файлы PDF
library-pdfs-add = Добавить PDF ...
library-pdfs-add-hint = Добавляет файл PDF в эту колоду.
library-pdfs-empty = В этой колоде пока нет файлов PDF.
library-search-query-label = Текст запроса
library-search-query-hint = status = new AND due <= 7d ORDER BY due
library-search-error-col = Столбец { $column }: { $message }
library-search-insert = Вставить { $text }
library-search-insert-hint = Вставляет это в текст в позиции курсора.
library-search-mode-standard = Обычный
library-search-mode-query = Запрос
library-table-sort-hint = Сортирует список по этому столбцу.
library-table-sort-a11y = Сортировать по: { $column }
library-table-sort-asc-a11y = Сортировать по: { $column }, по возрастанию
library-table-sort-desc-a11y = Сортировать по: { $column }, по убыванию
library-table-count-line = { $shown } из { $total } элементов
library-table-columns = Столбцы
library-table-columns-hint = Показывает или скрывает столбцы списка.
library-table-empty = Здесь пока нет элементов.
library-table-no-match = Нет подходящих элементов. Очистить поиск?
library-table-color-a11y = Цвет { $color }
library-table-open-hint = Открывает этот элемент.
library-table-inbox = Входящие
library-table-from = (из { $from })
ui-folders-sort-column-hint = Сортирует этот столбец.
folders-size-b = { $n } Б
folders-size-kb = { $n } КБ
folders-size-mb = { $n } МБ
folders-modified-recorded = Записано
folders-modified-today = Сегодня
folders-modified-yesterday = Вчера
folders-modified-days-ago = { $n ->
    [one] { $n } день назад
   *[other] { $n } дн. назад
}
folders-status-selected = Выбрано: «{ $name }» ({ $detail })
folders-status-in-view = { $n ->
    [one] { $n } элемент в списке
   *[other] Элементов в списке: { $n }
}
folders-grid-empty-starred = Избранных элементов пока нет.
folders-grid-empty-filter = Нет элементов, соответствующих этому фильтру.
folders-grid-empty = Эта папка пуста. Используйте + Папка или + Заметка, чтобы добавить содержимое.
library-bulk-changed = { $n ->
    [one] Изменён { $n } элемент.
   *[other] Изменено элементов: { $n }.
}
library-bulk-changed-skipped = { $n ->
    [one] Изменён { $n } элемент ({ $skipped }).
   *[other] Изменено элементов: { $n } ({ $skipped }).
}
library-bulk-skipped = пропущено { $count }: { $first }
library-bulk-change-error = Не удалось изменить элементы: { $error }
library-search-titles = Поиск по названиям
library-search-choice-selected = { $label }: { $value }
library-table-select-all-a11y = Выбрать все строки
library-table-select-row-a11y = Выбрать { $title }
library-import-need-stack = Сначала откройте колоду.
library-import-need-text = Сначала введите текст, из которого нужно создать карточки.
library-import-need-file = Сначала выберите файл для импорта.
library-import-created = { $n ->
    [one] Создана { $n } карточка.
   *[other] Создано карточек: { $n }.
}
library-import-created-skipped = { $base } Пропущено { $count }: { $list }
library-import-create-failed = Не удалось создать карточки: { $error }
library-browse-list-failed = Не удалось получить список элементов: { $error }
library-browse-card-needs-both = Карточке нужны лицевая и оборотная стороны.
library-browse-created = Создано.
library-browse-create-failed = Не удалось создать: { $error }
