# Draft translation (zh-Hant), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = 表格：依內文列數與欄數產生
ui-editor-macro-toc-help = 筆記的目錄
ui-editor-macro-code-help = 附帶語言標示的程式碼區塊
ui-editor-macro-quote-help = 引用區塊
ui-editor-macro-image-help = 選擇要新增的圖片
ui-editor-macro-color-help = 彩色文字
ui-editor-macro-rule-help = 水平分隔線 (---)
ui-editor-macro-header-help = 附帶層級的章節標題
ui-editor-macro-h-help = 簡寫標題
ui-editor-macro-arrow-right-help = 右箭頭 (->)
ui-editor-macro-arrow-right-short-help = 右箭頭簡寫
ui-editor-macro-arrow-left-help = 左箭頭 (<-)
ui-editor-macro-arrow-left-short-help = 左箭頭簡寫
ui-editor-macro-hide-help = 隱藏答案抽屜
ui-editor-macro-spoiler-help = 可摺疊劇透區塊
ui-editor-macro-panel-help = 提示或警告訊息區塊
ui-editor-macro-callout-help = 標註區塊
ui-editor-macro-link-help = Markdown 連結範本
ui-editor-macro-bold-help = 粗體文字 (**text**)
ui-editor-macro-b-help = 粗體文字簡寫
ui-editor-macro-italic-help = 斜體文字 (*text*)
ui-editor-macro-i-help = 斜體文字簡寫
ui-editor-macro-graph-help = Mermaid 流程圖範本
ui-editor-link-missing = 沒有標題為「{ $target }」的項目。
ui-editor-link-failed = 無法開啟連結：{ $error }
ui-editor-open-failed = 無法開啟：{ $error }
ui-editor-format-fit-failed = 無法讀取格式相符度：{ $error }
ui-editor-backlinks-failed = 無法尋找連結：{ $error }
ui-editor-graph-load-failed = 無法載入關聯圖：{ $error }
ui-editor-learn-need-save-report = 請先儲存模式，然後才能讀取其報告。
ui-editor-learn-report-failed = 無法讀取報告：{ $error }
ui-editor-learn-list-failed = 無法列出模式：{ $error }
ui-editor-learn-open-failed = 無法開啟模式：{ $error }
ui-editor-learn-fix-first = 尚未儲存：請先修復下方列出的項目。
ui-editor-learn-need-save-run = 請先儲存模式，然後才能執行。
ui-editor-canvas-new-note-label = 新增筆記
ui-editor-canvas-parse-failed = 無法讀取 { $path }，因此未作變更：{ $error }
ui-editor-canvas-undo-plain = 已變更畫布
ui-editor-canvas-undo-stack = 已變更 { $stack } 的畫布
ui-editor-canvas-save-failed = 無法儲存 { $stack } 的畫布：{ $error }。版面配置已保留；下次編輯時會重試。
ui-editor-canvas-node-fallback = 節點 { $id }
ui-editor-canvas-preview-type = **類型**：{ $kind }
ui-editor-canvas-preview-item-id = **項目 ID**：`{ $item_id }`
ui-editor-canvas-preview-pos = **位置**：({ $x }, { $y })
ui-editor-val-empty-title = 標題不能為空
ui-editor-val-field-title = 標題
ui-editor-val-field-desc = 描述
ui-editor-val-single-line = { $what } 必須是不含控制字元的單行文字
ui-editor-val-field-tag = 標籤
ui-editor-conflict-flush = 檔案已在 StudyFrog 外部被修改。請先使用「從磁碟重新載入」或「保留我的版本」。
ui-editor-learn-need-name = 請為模式命名
ui-editor-learn-need-start = 圖譜沒有起始節點
ui-editor-learn-report-runs = { $n ->
    [one] { $n } 次執行
   *[other] { $n } 次執行
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } 個項目
   *[other] { $n } 個項目
}
ui-editor-learn-report-counts = { $runs }（{ $finished } 次完成），已觸及 { $items }。
