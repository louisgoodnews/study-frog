# Draft translation (zh-Hant), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = （無標題）
ui-misc-grade-choice-line = 你的答案得分 { $pct } %（{ $rule }）。建議評分：{ $rating }。
ui-misc-console-script-text-a11y = 指令碼文字
ui-misc-console-error-end = 在結尾
ui-misc-console-error-line = 第 { $line } 行
ui-misc-console-error-detail = { $where }：{ $message }
ui-misc-console-line-plain = { $time }秒  { $text }
ui-misc-console-line-command = { $time }秒  › { $text }
ui-misc-console-line-error = { $time }秒  錯誤：{ $text }
ui-misc-console-line-event = { $time }秒  事件 { $text }
ui-misc-console-line-script = { $time }秒  + { $text }
ui-misc-console-line-stdout = { $time }秒  stdout：{ $text }
ui-misc-console-line-stderr = { $time }秒  stderr：{ $text }
ui-misc-prompts-exported = { $n ->
    [one] 已將 { $n } 個提示詞儲存至 { $folder }。
   *[other] 已將 { $n } 個提示詞儲存至 { $folder }。
}
ui-misc-prompts-not-text = { $name } 不是文字檔案。對於 PDF，請先將其文字複製到 .txt 檔案中。
ui-misc-prompts-file-empty = { $name } 為空。
ui-misc-run-progress-base = 已完成 { $done } · 剩餘 { $open }
ui-misc-run-progress-repeats = { $n ->
    [one] { $base }（1 次重複）
   *[other] { $base }（{ $n } 次重複）
}
ui-misc-clock-one-min = 還剩一分鐘
ui-misc-clock-ten-sec = 還剩十秒
ui-misc-clock-time-used = 已用時間 { $time }
ui-misc-run-time-line = { $pacing }，已用 { $used }
ui-misc-run-time-line-rate = { $pacing }，已用 { $used }，每分鐘 { $rate } 次作答
ui-misc-contrast-range-error = 請選擇 { $lo } 到 { $hi } 個項目進行對比練習。
ui-misc-contrast-saved = 已將辨析儲存至 { $targets }。
ui-misc-focus-break-over = 休息結束了。
ui-misc-focus-recorded = 已記錄 { $minutes } 分鐘專注時段；今日共 { $today } 分鐘。
ui-misc-focus-recorded-towards = 已為「{ $title }」記錄 { $minutes } 分鐘專注時段；今日共 { $today } 分鐘。
ui-misc-focus-record-failed = 無法記錄專注時段：{ $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } 分鐘的專注工作階段。
   *[other] { $n } 分鐘的專注工作階段。
}
ui-misc-tutorial-step-1-title = 建立一個牌組
ui-misc-tutorial-step-1-text = 牌組存放你為單一科目學習的內容。點擊頂部列的「+ Create」，類型選擇牌組，輸入名稱並建立。
ui-misc-tutorial-step-2-title = 建立一張卡片
ui-misc-tutorial-step-2-text = 再次點擊「+ Create」，類型維持為卡片，選擇你的牌組作為父項，並在正面寫下問題、背面寫下答案。
ui-misc-tutorial-step-3-title = 練習卡片
ui-misc-tutorial-step-3-text = 選擇你的牌組並開始練習，按空白鍵查看答案，並用 1 到 4 評分記錄你的熟悉程度。
ui-misc-tutorial-step-4-title = 規劃學習時段
ui-misc-tutorial-step-4-text = 在行事曆中選定一天並為你的牌組新增學習時段，讓 StudyFrog 提醒你。
ui-misc-run-compare-failed = 無法比對你的回答：{ $error }
ui-misc-run-exam-compare-failed = 無法比對某個回答；計為 0 分：{ $error }
ui-misc-run-rerate-failed = 無法變更評分：{ $error }
ui-misc-run-format-fit-failed = 無法讀取格式比對：{ $error }
ui-misc-run-save-step-failed = 無法儲存你的進度：{ $error }
ui-misc-run-start-failed = 無法開始練習：{ $error }
ui-misc-run-load-item-failed = 無法載入項目：{ $error }
ui-misc-run-item-unloaded = （此項目無法載入：{ $error }）
ui-misc-search-failed = 搜尋失敗：{ $error }
ui-misc-console-exported = 主控台日誌已寫入 { $path }。
ui-misc-console-export-failed = 無法寫入主控台日誌：{ $error }
ui-misc-jobs-load-failed = 無法讀取工作：{ $error }
ui-misc-jobs-saved = 已儲存。新設定將於下次執行時生效。
ui-misc-jobs-need-name-script = 新工作需要名稱與指令碼。
ui-misc-jobs-duplicate = 名為 { $name } 的工作已存在。
ui-misc-jobs-added = 已新增。請設定其排程或事件，然後儲存。
ui-misc-help-need-vault = 請先開啟一個知識庫：你自己的說明頁面存放在其中。
ui-misc-help-default-page-name = 我的頁面
ui-misc-help-fallback-title = 頁面
ui-misc-help-copy-name = { $title }（我的複本）
ui-misc-help-saved = 已儲存「{ $name }」。
ui-misc-help-deleted = 頁面已刪除。
ui-misc-help-delete-failed = 無法刪除頁面：{ $error }
ui-misc-help-unknown-link = 沒有名為「{ $target }」的說明頁面。
ui-misc-help-load-failed = 無法讀取你的說明頁面：{ $error }
ui-misc-poll-failed = 檢查知識庫失敗：{ $error }
ui-misc-studio-opened = 已開啟 { $path }
ui-misc-studio-open-failed = 無法開啟 { $path }：{ $error }
ui-misc-studio-saved = 已將指令碼儲存至 { $path }
ui-misc-studio-save-failed = 無法儲存指令碼：{ $error }
ui-misc-studio-result = 結果：{ $value }
ui-misc-studio-error = 指令碼錯誤：{ $error }
ui-misc-jobs-reading = 正在讀取工作…
ui-misc-console-cut = …（已截斷）
ui-misc-console-script-finished = 已完成
ui-misc-console-script-timeout = 已逾時
ui-misc-console-script-failed = 失敗（結束碼 { $code }）
ui-misc-console-script-line = 指令碼 { $job } { $how }
ui-misc-choice-no-item = 收到選擇訊息但沒有選擇項目
ui-misc-choice-already-answered = 此選擇已作答
ui-misc-choice-bad-options = 所選選項與項目不相符
ui-misc-choice-bad-option-num = 選項 { $number } 不在該卡片上
ui-misc-choice-nothing-chosen = 未選擇任何內容就請求了提交
ui-misc-nav-need-vault = { $screen } 畫面需要開啟一個知識庫
ui-misc-console-script-started = 已啟動 { $job }；完成後將顯示輸出
ui-misc-jobs-access-read = 讀取
ui-misc-jobs-access-write = 寫入
ui-misc-jobs-access-destructive = 破壞性
ui-misc-canvas-badge-card = 卡片
ui-misc-canvas-badge-note = 筆記
ui-misc-canvas-badge-text = 文字
