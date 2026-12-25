# Draft translation (zh-Hans), not yet reviewed by a native speaker. Source: locales/en/ui-folders.ftl.
folders-dialog-new-title = 新建文件夹
folders-dialog-create-in = 创建于: /{ $parent }
folders-dialog-folder-name-a11y = 文件夹名称
folders-dialog-mark-stack = 标记为牌组
folders-dialog-create = 创建
folders-dialog-create-hint = 创建该文件夹。
folders-dialog-create-a11y = 创建文件夹
folders-dialog-cancel-hint = 不作更改并关闭。
folders-dialog-cancel-new-a11y = 取消创建文件夹
folders-dialog-confirm-move-title = 确认跨牌组移动
folders-dialog-confirm-move-body = 正在将 { $count } 个条目移至“{ $title }”。这将更改它们的主牌组。
folders-dialog-confirm-move-btn = 确认移动
folders-dialog-confirm-move-hint = 按所示方式移动条目。
folders-dialog-confirm-move-a11y = 确认移动
folders-dialog-cancel-move-a11y = 取消移动
folders-dialog-confirm-delete-title = 确认删除
folders-dialog-confirm-delete-body = 删除“{ $target }”？这将删除 { $count } 个文件。
folders-dialog-delete = 删除
folders-dialog-delete-hint = 确认后将永久删除。
folders-dialog-confirm-delete-a11y = 确认删除
folders-dialog-cancel-delete-a11y = 取消删除
folders-move-title = 移动“{ $src }”
folders-move-select-dest = 选择目标文件夹：
folders-move-root = /（根目录）
folders-move-root-a11y = 目标根文件夹
folders-move-folder-a11y = 目标文件夹 { $path }
folders-move-btn = 移动
folders-move-btn-hint = 将其移动到其他位置。
folders-move-entry-a11y = 移动条目
folders-move-cancel-a11y = 取消移动目标
folders-headline-title = 文件夹
folders-count-folders = { $n ->
    [one] { $n } 个文件夹
   *[other] { $n } 个文件夹
}
folders-count-files = { $n ->
    [one] { $n } 个文件
   *[other] { $n } 个文件
}
folders-headline-counts = { $folders }，{ $files }
folders-list-empty = 此文件夹中没有可显示的条目。
folders-col-name = 名称
folders-col-type = 类型
folders-col-size = 大小
folders-col-modified = 修改时间
folders-sort-by-hint = 按{ $column }排序。
folders-sort-by-a11y = 按{ $column }排序
folders-item-count = { $n ->
    [one] { $n } 个条目
   *[other] { $n } 个条目
}
folders-star-hint = 为此条目加星标或取消星标。
folders-star-a11y = 星标 { $name }
folders-nav-back-hint = 返回上一个文件夹。
folders-nav-back-a11y = 返回文件夹
folders-nav-forward-hint = 前进到下一个文件夹。
folders-nav-forward-a11y = 前进文件夹
folders-nav-up-hint = 返回上一级文件夹。
folders-nav-up-a11y = 上级文件夹
folders-breadcrumb-root-hint = 转到仓库根目录。
folders-breadcrumb-a11y = 路径 { $name }
folders-view-grid = 网格
folders-view-grid-a11y = 网格视图
folders-view-list = 列表
folders-view-list-a11y = 列表视图
folders-view-tree = 树形
folders-view-tree-a11y = 树形视图
folders-view-switch-hint = 切换到{ $view }。
folders-sort-order-a11y = 排序方式
folders-sort-name-asc = 名称（A 到 Z）
folders-sort-name-desc = 名称（Z 到 A）
folders-sort-mtime-desc = 修改时间（最新）
folders-sort-mtime-asc = 修改时间（最旧）
folders-sort-kind-asc = 类型（A 到 Z）
folders-sort-kind-desc = 类型（Z 到 A）
folders-sort-size-desc = 大小（从大到小）
folders-sort-size-asc = 大小（从小到大）
folders-filter-hint = 筛选文件夹…
folders-filter-a11y = 筛选文件夹
folders-new-note-btn = + 笔记
folders-new-note-hint = 新建一条笔记。
folders-new-note-a11y = 新建笔记
folders-new-folder-btn = + 文件夹
folders-new-folder-hint = 创建一个新文件夹。
folders-new-folder-a11y = 新建文件夹
folders-first-btn = 文件夹优先
folders-first-hint = 将文件夹排在文件前面。
folders-starred-btn = * 已加星标
folders-starred-hint = 仅显示已加星标的条目。
folders-starred-a11y = 星标筛选
folders-expand-btn = 展开
folders-expand-hint = 显示隐藏部分。
folders-expand-a11y = 全部展开
folders-collapse-btn = 折叠
folders-collapse-hint = 隐藏详细信息。
folders-collapse-a11y = 全部折叠
folders-menu-unmark-stack = 转为普通文件夹
folders-menu-unmark-stack-hint = 将此牌组变回普通文件夹。
folders-menu-mark-stack = 标记为牌组文件夹
folders-menu-mark-stack-hint = 将此文件夹设为牌组。
folders-menu-show-items = 在条目中显示
folders-menu-show-items-hint = 在条目列表中显示它。
folders-menu-rename = 重命名
folders-menu-rename-hint = 重命名为您输入的新名称。
folders-menu-rename-folder-a11y = 重命名文件夹
folders-menu-move-to = 移动到…
folders-menu-move-to-hint = 将其移动到您选择的牌组或文件夹。
folders-menu-move-folder-a11y = 将文件夹移动到
folders-menu-delete-hint = 确认后删除此文件或文件夹。
folders-menu-delete-folder-a11y = 删除文件夹
folders-menu-open = 打开
folders-menu-open-hint = 打开此文件。
folders-menu-open-file-a11y = 打开文件
folders-menu-rename-file-a11y = 重命名文件
folders-menu-move-file-a11y = 将文件移动到
folders-menu-delete-file-a11y = 删除文件
folders-tree-toggle-hint = 打开或关闭此文件夹。
folders-tree-toggle-a11y = 切换 { $name }
folders-badge-stack = [S]
folders-badge-folder = [F]
folders-badge-pdf = [PDF]
folders-badge-image = [IMG]
folders-badge-other = [{ $ext }]
folders-tree-rename-a11y = 重命名 { $name }
library-cards-scheduler-default = { $name }（默认）
library-cards-inside-other = 位于另一个牌组内
library-cards-in-place = 位于 { $place }
library-cards-count-cards = { $n } 张卡片
library-cards-count-notes = { $n } 条笔记
library-cards-count-questions = { $n } 道题
library-cards-empty = 空
library-cards-limits = { $scheduler } · 每日 { $new } 新学 / { $review } 复习
library-list-stacks = 牌组
library-list-inbox = 收件箱 ({ $count })
library-list-all-items = 所有条目
library-list-overview = 概览
library-list-new-stack = 新建牌组…
library-list-new-stack-hint = 新建一个牌组并将条目放入其中。
library-overview-title = 所有牌组
library-overview-counts = { $stacks } 个牌组，{ $items } 个条目
library-overview-empty = 还没有牌组。请使用“创建”，或在仓库中添加包含 _stack.md 文件的文件夹。
library-overview-inbox = 收件箱：牌组外的 { $count } 个条目
library-overview-problems = 问题 ({ $count })
library-bulk-filters = 筛选器
library-bulk-no-filters = 还没有已保存的筛选器。
library-bulk-open-filter-hint = 打开此已保存的筛选器。
library-bulk-remove-filter = 移除 { $name }
library-bulk-remove-filter-hint = 移除此已保存的筛选器；条目会保留。
library-bulk-filter-name = 此筛选器的名称
library-bulk-save-filter = 保存当前筛选器
library-bulk-save-filter-hint = 以指定名称保存当前筛选器。
library-bulk-filters-hint = 显示列表筛选器。
library-bulk-undo = 撤销上次更改
library-bulk-undo-hint = 撤销对条目的上次更改。
library-bulk-selected = 已选择 { $count } 个
library-bulk-export-pdf = 导出为 PDF…
library-bulk-export-pdf-hint = 将此保存为您选择的 PDF 文件。
library-bulk-contrast = 对比练习
library-bulk-contrast-hint = 开始比较两个条目的练习。
library-bulk-clear = 清除选择
library-bulk-clear-hint = 清除当前选择。
library-bulk-set-status = 设置状态
library-bulk-set-status-item-hint = 将所选条目的状态设为此状态。
library-bulk-set-status-hint = 设置所选条目的状态。
library-bulk-set-priority = 设置优先级
library-bulk-set-priority-item-hint = 将所选条目的优先级设为此优先级。
library-bulk-set-priority-hint = 设置所选条目的优先级。
library-bulk-set-difficulty = 设置难度
library-bulk-set-difficulty-item-hint = 将所选条目的难度设为此难度。
library-bulk-set-difficulty-hint = 设置所选条目的难度。
library-bulk-move-stack = 移至牌组
library-bulk-move-stack-item-hint = 将所选条目移至此牌组。
library-bulk-move-stack-a11y = 移至牌组 { $title }
library-bulk-move-stack-hint = 将所选条目移至牌组。
library-bulk-add-stack = 添加到牌组
library-bulk-add-stack-item-hint = 将所选条目添加到此牌组。
library-bulk-add-stack-a11y = 添加到牌组 { $title }
library-bulk-add-stack-hint = 将其添加到牌组。
library-bulk-tag = 标签
library-bulk-add-tag = 添加标签
library-bulk-add-tag-hint = 为条目添加标签。
library-bulk-remove-tag = 移除标签
library-bulk-remove-tag-hint = 从条目中移除此标签。
library-bulk-delete-hint = 确认后删除所选条目。
library-bulk-delete-ask = { $n ->
    [one] 删除所选的 { $n } 个条目？
   *[other] 删除所选的 { $n } 个条目？
}
library-bulk-delete-yes = 是的，删除
library-bulk-delete-yes-hint = 永久删除。
library-bulk-delete-keep = 保留它们
library-bulk-delete-keep-hint = 保留已有的条目。
library-keys-missing-hint = 有 { $count } 个牌组和条目还没有键（例如 FLASHCARD_12）
library-keys-assign-ellipsis = 分配键…
library-keys-confirm-ask = 为 { $count } 个没有键的牌组和条目分配键（STACK_1, FLASHCARD_1, NOTE_1, QUESTION_1, ...）？每个文件都会添加一行 `key:`；撤销可恢复。
library-keys-assign = 分配键
library-keys-assign-hint = 为每个没有键的条目分配键。
library-pdfs-unreadable = 无法读取
library-pdfs-pages = { $n ->
    [one] { $n } 页
   *[other] { $n } 页
}
library-pdfs-new-name = 新文件名
library-pdfs-pill = pdf
library-pdfs-heading = PDF 文件
library-pdfs-add = 添加 PDF ...
library-pdfs-add-hint = 向此牌组添加一个 PDF 文件。
library-pdfs-empty = 此牌组中还没有 PDF 文件。
library-search-query-label = 查询文本
library-search-query-hint = status = new AND due <= 7d ORDER BY due
library-search-error-col = 第 { $column } 列: { $message }
library-search-insert = 插入 { $text }
library-search-insert-hint = 在光标处将其插入文本。
library-search-mode-standard = 标准
library-search-mode-query = 查询
library-table-sort-hint = 按此列对列表排序。
library-table-sort-a11y = 按{ $column }排序
library-table-sort-asc-a11y = 按{ $column }排序，升序
library-table-sort-desc-a11y = 按{ $column }排序，降序
library-table-count-line = { $shown } / { $total } 个条目
library-table-columns = 列
library-table-columns-hint = 显示或隐藏列表列。
library-table-empty = 这里还没有条目。
library-table-no-match = 没有匹配的条目。清除搜索？
library-table-color-a11y = 颜色 { $color }
library-table-open-hint = 打开此条目。
library-table-inbox = 收件箱
library-table-from = （来自 { $from }）
ui-folders-sort-column-hint = 排序此列。
folders-size-b = { $n } B
folders-size-kb = { $n } KB
folders-size-mb = { $n } MB
folders-modified-recorded = 已记录
folders-modified-today = 今天
folders-modified-yesterday = 昨天
folders-modified-days-ago = { $n ->
    [one] { $n } 天前
   *[other] { $n } 天前
}
folders-status-selected = 已选择“{ $name }”({ $detail })
folders-status-in-view = { $n ->
    [one] 视图中有 { $n } 项
   *[other] 视图中有 { $n } 项
}
folders-grid-empty-starred = 尚无星标项目。
folders-grid-empty-filter = 没有项目匹配此筛选条件。
folders-grid-empty = 此文件夹为空。请使用 + 文件夹 或 + 笔记 添加内容。
library-bulk-changed = { $n ->
    [one] 已更改 { $n } 项。
   *[other] 已更改 { $n } 项。
}
library-bulk-changed-skipped = { $n ->
    [one] 已更改 { $n } 项（{ $skipped }）。
   *[other] 已更改 { $n } 项（{ $skipped }）。
}
library-bulk-skipped = { $count } 项保留不变：{ $first }
library-bulk-change-error = 无法更改项目：{ $error }
library-search-titles = 搜索标题
library-search-choice-selected = { $label }：{ $value }
library-table-select-all-a11y = 全选所有行
library-table-select-row-a11y = 选择 { $title }
library-import-need-stack = 请先打开一个牌组。
library-import-need-text = 请先输入用于生成卡片的文本。
library-import-need-file = 请先选择要导入的文件。
library-import-created = { $n ->
    [one] 已创建 { $n } 张卡片。
   *[other] 已创建 { $n } 张卡片。
}
library-import-created-skipped = { $base } 已跳过 { $count } 项：{ $list }
library-import-create-failed = 无法创建卡片：{ $error }
library-browse-list-failed = 无法列出条目：{ $error }
library-browse-card-needs-both = 卡片需要正面和背面。
library-browse-created = 已创建。
library-browse-create-failed = 无法创建：{ $error }
