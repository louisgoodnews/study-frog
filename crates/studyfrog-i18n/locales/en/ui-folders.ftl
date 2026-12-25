# English source catalogue, area "ui-folders".
folders-dialog-new-title = New Folder
folders-dialog-create-in = Create in: /{ $parent }
folders-dialog-folder-name-a11y = Folder name
folders-dialog-mark-stack = Mark as stack
folders-dialog-create = Create
folders-dialog-create-hint = Creates it.
folders-dialog-create-a11y = Create folder
folders-dialog-cancel-hint = Closes this without making the change.
folders-dialog-cancel-new-a11y = Cancel folder creation
folders-dialog-confirm-move-title = Confirm Move Across Stacks
folders-dialog-confirm-move-body = Moving { $count } items to '{ $title }'. This will change their primary stack.
folders-dialog-confirm-move-btn = Confirm Move
folders-dialog-confirm-move-hint = Moves the reviews as shown.
folders-dialog-confirm-move-a11y = Confirm move
folders-dialog-cancel-move-a11y = Cancel move
folders-dialog-confirm-delete-title = Confirm Deletion
folders-dialog-confirm-delete-body = Delete '{ $target }'? This will delete { $count } files.
folders-dialog-delete = Delete
folders-dialog-delete-hint = Deletes it for good, after you confirm.
folders-dialog-confirm-delete-a11y = Confirm delete
folders-dialog-cancel-delete-a11y = Cancel delete
folders-move-title = Move "{ $src }"
folders-move-select-dest = Select destination folder:
folders-move-root = / (root)
folders-move-root-a11y = Destination root folder
folders-move-folder-a11y = Destination folder { $path }
folders-move-btn = Move
folders-move-btn-hint = Moves this to another place.
folders-move-entry-a11y = Move entry
folders-move-cancel-a11y = Cancel move destination
folders-headline-title = Folders
folders-count-folders = { $n ->
    [one] { $n } folder
   *[other] { $n } folders
}
folders-count-files = { $n ->
    [one] { $n } file
   *[other] { $n } files
}
folders-headline-counts = { $folders }, { $files }
folders-list-empty = No entries to show in this folder.
folders-col-name = Name
folders-col-type = Type
folders-col-size = Size
folders-col-modified = Modified
folders-sort-by-hint = Sort by { $column }.
folders-sort-by-a11y = Sort by { $column }
folders-item-count = { $n ->
    [one] { $n } item
   *[other] { $n } items
}
folders-star-hint = Star or unstar this item.
folders-star-a11y = Star { $name }
folders-nav-back-hint = Go back to previous folder.
folders-nav-back-a11y = Folder back
folders-nav-forward-hint = Go forward to next folder.
folders-nav-forward-a11y = Folder forward
folders-nav-up-hint = Go up to parent folder.
folders-nav-up-a11y = Folder up
folders-breadcrumb-root-hint = Go to vault root.
folders-breadcrumb-a11y = Path { $name }
folders-view-grid = Grid
folders-view-grid-a11y = Grid view
folders-view-list = List
folders-view-list-a11y = List view
folders-view-tree = Tree
folders-view-tree-a11y = Tree view
folders-view-switch-hint = Switch to { $view }.
folders-sort-order-a11y = Sort order
folders-sort-name-asc = Name (A to Z)
folders-sort-name-desc = Name (Z to A)
folders-sort-mtime-desc = Modified (newest)
folders-sort-mtime-asc = Modified (oldest)
folders-sort-kind-asc = Type (A to Z)
folders-sort-kind-desc = Type (Z to A)
folders-sort-size-desc = Size (largest)
folders-sort-size-asc = Size (smallest)
folders-filter-hint = Filter folder…
folders-filter-a11y = Filter folder
folders-new-note-btn = + Note
folders-new-note-hint = Starts a new note.
folders-new-note-a11y = New note
folders-new-folder-btn = + Folder
folders-new-folder-hint = Makes a new folder.
folders-new-folder-a11y = New folder
folders-first-btn = Folders first
folders-first-hint = Keep folders before files.
folders-starred-btn = * Starred
folders-starred-hint = Show only starred items.
folders-starred-a11y = Starred filter
folders-expand-btn = Expand
folders-expand-hint = Shows the hidden part.
folders-expand-a11y = Expand all
folders-collapse-btn = Collapse
folders-collapse-hint = Hides the detail.
folders-collapse-a11y = Collapse all
folders-menu-unmark-stack = Convert to normal folder
folders-menu-unmark-stack-hint = Turns this stack back into a normal folder.
folders-menu-mark-stack = Mark as stack folder
folders-menu-mark-stack-hint = Makes this folder a stack.
folders-menu-show-items = Show in Items
folders-menu-show-items-hint = Shows this in the item list.
folders-menu-rename = Rename
folders-menu-rename-hint = Renames this to a new name you type.
folders-menu-rename-folder-a11y = Rename folder
folders-menu-move-to = Move to…
folders-menu-move-to-hint = Moves this to a stack or folder you choose.
folders-menu-move-folder-a11y = Move folder to
folders-menu-delete-hint = Deletes this file or folder after you confirm.
folders-menu-delete-folder-a11y = Delete folder
folders-menu-open = Open
folders-menu-open-hint = Opens this file.
folders-menu-open-file-a11y = Open file
folders-menu-rename-file-a11y = Rename file
folders-menu-move-file-a11y = Move file to
folders-menu-delete-file-a11y = Delete file
folders-tree-toggle-hint = Opens or closes this folder.
folders-tree-toggle-a11y = Toggle { $name }
folders-badge-stack = [S]
folders-badge-folder = [F]
folders-badge-pdf = [PDF]
folders-badge-image = [IMG]
folders-badge-other = [{ $ext }]
folders-tree-rename-a11y = Rename { $name }
library-cards-scheduler-default = { $name } (default)
library-cards-inside-other = inside another stack
library-cards-in-place = in { $place }
library-cards-count-cards = { $n } cards
library-cards-count-notes = { $n } notes
library-cards-count-questions = { $n } questions
library-cards-empty = empty
library-cards-limits = { $scheduler } · { $new } new / { $review } reviews a day
library-list-stacks = STACKS
library-list-inbox = Inbox ({ $count })
library-list-all-items = All items
library-list-overview = Overview
library-list-new-stack = New stack…
library-list-new-stack-hint = Makes a new stack and puts the items in it.
library-overview-title = All stacks
library-overview-counts = { $stacks } stacks, { $items } items
library-overview-empty = No stacks yet. Use Create, or add a folder with a _stack.md file to the vault.
library-overview-inbox = Inbox: { $count } items outside any stack
library-overview-problems = Problems ({ $count })
library-bulk-filters = Filters
library-bulk-no-filters = No saved filters yet.
library-bulk-open-filter-hint = Opens this saved filter.
library-bulk-remove-filter = Remove { $name }
library-bulk-remove-filter-hint = Removes this saved filter; the items are kept.
library-bulk-filter-name = Name for this filter
library-bulk-save-filter = Save current filter
library-bulk-save-filter-hint = Saves the current filters under a name.
library-bulk-filters-hint = Shows filters for the list.
library-bulk-undo = Undo last change
library-bulk-undo-hint = Undoes the last change to the reviews.
library-bulk-selected = { $count } selected
library-bulk-export-pdf = Export to PDF…
library-bulk-export-pdf-hint = Writes this as a PDF file you choose.
library-bulk-contrast = Contrastive drill
library-bulk-contrast-hint = Starts a drill that compares two items.
library-bulk-clear = Clear selection
library-bulk-clear-hint = Clears the selection.
library-bulk-set-status = Set status
library-bulk-set-status-item-hint = Sets the status of the selected items to this.
library-bulk-set-status-hint = Sets the status of the selected items.
library-bulk-set-priority = Set priority
library-bulk-set-priority-item-hint = Sets the priority of the selected items to this.
library-bulk-set-priority-hint = Sets the priority of the selected items.
library-bulk-set-difficulty = Set difficulty
library-bulk-set-difficulty-item-hint = Sets the difficulty of the selected items to this.
library-bulk-set-difficulty-hint = Sets the difficulty of the selected items.
library-bulk-move-stack = Move to stack
library-bulk-move-stack-item-hint = Moves the selected items into this stack.
library-bulk-move-stack-a11y = Move to stack { $title }
library-bulk-move-stack-hint = Moves the selected items into a stack.
library-bulk-add-stack = Add to stack
library-bulk-add-stack-item-hint = Adds the selected items to this stack.
library-bulk-add-stack-a11y = Add to stack { $title }
library-bulk-add-stack-hint = Adds this to a stack.
library-bulk-tag = Tag
library-bulk-add-tag = Add tag
library-bulk-add-tag-hint = Adds a tag to the item.
library-bulk-remove-tag = Remove tag
library-bulk-remove-tag-hint = Removes this tag from the item.
library-bulk-delete-hint = Deletes the selected items after you confirm.
library-bulk-delete-ask = { $n ->
    [one] Delete { $n } selected item?
   *[other] Delete { $n } selected items?
}
library-bulk-delete-yes = Yes, delete
library-bulk-delete-yes-hint = Deletes it for good.
library-bulk-delete-keep = Keep them
library-bulk-delete-keep-hint = Keeps the items that were already there.
library-keys-missing-hint = { $count } stacks and items have no key (such as FLASHCARD_12) yet
library-keys-assign-ellipsis = Assign keys…
library-keys-confirm-ask = Give the { $count } stacks and items without a key their key (STACK_1, FLASHCARD_1, NOTE_1, QUESTION_1, ...)? A `key:` line is added to each file; Undo takes it back.
library-keys-assign = Assign keys
library-keys-assign-hint = Gives every item without a key a key.
library-pdfs-unreadable = cannot be read
library-pdfs-pages = { $n ->
    [one] { $n } page
   *[other] { $n } pages
}
library-pdfs-new-name = New file name
library-pdfs-pill = pdf
library-pdfs-heading = PDF files
library-pdfs-add = Add PDF ...
library-pdfs-add-hint = Adds a PDF file to this stack.
library-pdfs-empty = No PDF files in this stack yet.
library-search-query-label = Query text
library-search-query-hint = status = new AND due <= 7d ORDER BY due
library-search-error-col = Column { $column }: { $message }
library-search-insert = Insert { $text }
library-search-insert-hint = Puts this into the text at the cursor.
library-search-mode-standard = Standard
library-search-mode-query = Query
library-table-sort-hint = Sorts the list by this column.
library-table-sort-a11y = Sort by { $column }
library-table-sort-asc-a11y = Sort by { $column }, sorted ascending
library-table-sort-desc-a11y = Sort by { $column }, sorted descending
library-table-count-line = { $shown } of { $total } items
library-table-columns = Columns
library-table-columns-hint = Shows or hides the columns of the list.
library-table-empty = No items here yet.
library-table-no-match = No items match. Clear the search?
library-table-color-a11y = Color { $color }
library-table-open-hint = Opens this item.
library-table-inbox = Inbox
library-table-from = (from { $from })
ui-folders-sort-column-hint = Sorts this column.
folders-size-b = { $n } B
folders-size-kb = { $n } KB
folders-size-mb = { $n } MB
folders-modified-recorded = Recorded
folders-modified-today = Today
folders-modified-yesterday = Yesterday
folders-modified-days-ago = { $n ->
    [one] { $n } day ago
   *[other] { $n } days ago
}
folders-status-selected = "{ $name }" selected ({ $detail })
folders-status-in-view = { $n ->
    [one] { $n } item in view
   *[other] { $n } items in view
}
folders-grid-empty-starred = No starred items yet.
folders-grid-empty-filter = No items match this filter.
folders-grid-empty = This folder is empty. Use + Folder or + Note to add something.
library-bulk-changed = { $n ->
    [one] Changed { $n } item.
   *[other] Changed { $n } items.
}
library-bulk-changed-skipped = { $n ->
    [one] Changed { $n } item ({ $skipped }).
   *[other] Changed { $n } items ({ $skipped }).
}
library-bulk-skipped = { $count } left alone: { $first }
library-bulk-change-error = Could not change the items: { $error }
library-search-titles = Search titles
library-search-choice-selected = { $label }: { $value }
library-table-select-all-a11y = Select all rows
library-table-select-row-a11y = Select { $title }
library-import-need-stack = Open a stack first.
library-import-need-text = Write the text to make cards from first.
library-import-need-file = Choose the file to import first.
library-import-created = { $n ->
    [one] Created { $n } card.
   *[other] Created { $n } cards.
}
library-import-created-skipped = { $base } Skipped { $count }: { $list }
library-import-create-failed = Could not create the cards: { $error }
library-browse-list-failed = Could not list the items: { $error }
library-browse-card-needs-both = A card needs a front and a back.
library-browse-created = Created.
library-browse-create-failed = Could not create it: { $error }
