# Draft translation (zh-Hant), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = 進度正常：考試當天 { $pct } % 的卡片可維持 90 % 的記憶率。
reports-pacer-behind = 進度落後：考試當天僅有 { $pct } % 的卡片可維持 90 % 的記憶率；請增加每日學習量或提前開始。
reports-pacer-exam-line = { $n ->
    [one] { $title }：{ $date } 考試，還有 { $n } 天。
   *[other] { $title }：{ $date } 考試，還有 { $n } 天。
}
reports-pacer-new-cards = { $n ->
    [one] { $n } 張新卡片
   *[other] { $n } 張新卡片
}
reports-pacer-days = { $n ->
    [one] { $n } 天
   *[other] { $n } 天
}
reports-pacer-study-line = 在 { $study_days } 內每天學習 { $new_cards }（{ $unseen } 張從未見過），最後保留 { $rest_days } 用於鞏固。
reports-pacer-reviews = { $n ->
    [one] { $n } 次複習
   *[other] { $n } 次複習
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } 分鐘
   *[other] { $formatted } 分鐘
}
reports-pacer-cards = { $n ->
    [one] { $n } 張卡片
   *[other] { $n } 張卡片
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } 次鞏固複習
   *[other] { $n } 次鞏固複習
}
reports-pacer-workload-line = 每天約 { $reviews } 與 { $minutes }；若不再複習，{ $volatile_cards } 將跌破 90 %，最後階段約需 { $consolidation_reviews }。
reports-cog-bin-plus = { $start }+ 秒
reports-cog-scatter-zero = 0 秒
reports-cog-scatter-words-top = { $top } 秒 字數
reports-cog-scatter-answer-top = { $top } 秒 作答
reports-forecast-days-range = 第 { $from }-{ $to } 天
reports-forecast-unit-reviews = 次複習
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = 新卡 { $new }、學習中 { $learning }、較新 { $young }、成熟 { $mature }；一般 { $typical }，在輕鬆或忙碌情況下為 { $low } 至 { $high } { $unit }
reports-exp-compute-failed = 無法計算表現數據：{ $error }
reports-drill-busy = 請先完成或停止目前的練習。
reports-compute-failed = 無法計算報告：{ $error }
reports-retention-updated = 目標記憶保留率已變更；正在重新計算報告。
reports-retention-update-failed = 無法變更目標記憶保留率：{ $error }
reports-csv-no-folder = 未選擇任何資料夾，因此未寫入報告。
