# Draft translation (zh-Hans), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = 表格：按正文行数与列数生成
ui-editor-macro-toc-help = 笔记的目录
ui-editor-macro-code-help = 带语言标识的代码块
ui-editor-macro-quote-help = 引用块
ui-editor-macro-image-help = 选择要添加的图片
ui-editor-macro-color-help = 彩色文本
ui-editor-macro-rule-help = 水平分隔线 (---)
ui-editor-macro-header-help = 带层级的章节标题
ui-editor-macro-h-help = 简写标题
ui-editor-macro-arrow-right-help = 右箭头 (->)
ui-editor-macro-arrow-right-short-help = 右箭头简写
ui-editor-macro-arrow-left-help = 左箭头 (<-)
ui-editor-macro-arrow-left-short-help = 左箭头简写
ui-editor-macro-hide-help = 隐藏答案抽屉
ui-editor-macro-spoiler-help = 可折叠剧透块
ui-editor-macro-panel-help = 提示或警告信息块
ui-editor-macro-callout-help = 标注块
ui-editor-macro-link-help = Markdown 链接模板
ui-editor-macro-bold-help = 粗体文本 (**text**)
ui-editor-macro-b-help = 粗体文本简写
ui-editor-macro-italic-help = 斜体文本 (*text*)
ui-editor-macro-i-help = 斜体文本简写
ui-editor-macro-graph-help = Mermaid 流程图模板
ui-editor-link-missing = 没有标题为“{ $target }”的条目。
ui-editor-link-failed = 无法打开链接：{ $error }
ui-editor-open-failed = 无法打开：{ $error }
ui-editor-format-fit-failed = 无法读取格式匹配度：{ $error }
ui-editor-backlinks-failed = 无法查找链接：{ $error }
ui-editor-graph-load-failed = 无法加载关系图：{ $error }
ui-editor-learn-need-save-report = 请先保存模式，然后才能读取其报告。
ui-editor-learn-report-failed = 无法读取报告：{ $error }
ui-editor-learn-list-failed = 无法列出模式：{ $error }
ui-editor-learn-open-failed = 无法打开模式：{ $error }
ui-editor-learn-fix-first = 未保存：请先修复下面列出的问题。
ui-editor-learn-need-save-run = 请先保存模式，然后才能运行。
ui-editor-canvas-new-note-label = 新建笔记
ui-editor-canvas-parse-failed = 无法读取 { $path }，因此未作更改：{ $error }
ui-editor-canvas-undo-plain = 已更改画布
ui-editor-canvas-undo-stack = 已更改 { $stack } 的画布
ui-editor-canvas-save-failed = 无法保存 { $stack } 的画布：{ $error }。布局已保留；下次编辑时会重试。
ui-editor-canvas-node-fallback = 节点 { $id }
ui-editor-canvas-preview-type = **类型**：{ $kind }
ui-editor-canvas-preview-item-id = **条目 ID**：`{ $item_id }`
ui-editor-canvas-preview-pos = **位置**：({ $x }, { $y })
ui-editor-val-empty-title = 标题不能为空
ui-editor-val-field-title = 标题
ui-editor-val-field-desc = 描述
ui-editor-val-single-line = { $what } 必须是不含控制字符的单行文本
ui-editor-val-field-tag = 标签
ui-editor-conflict-flush = 文件已在 StudyFrog 外部被修改。请先使用“从磁盘重新加载”或“保留我的版本”。
ui-editor-learn-need-name = 请为模式命名
ui-editor-learn-need-start = 图谱没有起始节点
ui-editor-learn-report-runs = { $n ->
    [one] { $n } 次运行
   *[other] { $n } 次运行
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } 个条目
   *[other] { $n } 个条目
}
ui-editor-learn-report-counts = { $runs }（{ $finished } 次已完成），到达 { $items }。
