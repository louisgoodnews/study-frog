# Draft translation (zh-Hans), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = 进度正常：考试当天 { $pct } % 的卡片可保持 90 % 的记忆率。
reports-pacer-behind = 进度落后：考试当天仅有 { $pct } % 的卡片可保持 90 % 的记忆率；请增加每日学习量或提前开始。
reports-pacer-exam-line = { $n ->
    [one] { $title }：{ $date } 考试，还有 { $n } 天。
   *[other] { $title }：{ $date } 考试，还有 { $n } 天。
}
reports-pacer-new-cards = { $n ->
    [one] { $n } 张新卡片
   *[other] { $n } 张新卡片
}
reports-pacer-days = { $n ->
    [one] { $n } 天
   *[other] { $n } 天
}
reports-pacer-study-line = 在 { $study_days } 内每天学习 { $new_cards }（{ $unseen } 张从未见过），最后留出 { $rest_days } 用于巩固。
reports-pacer-reviews = { $n ->
    [one] { $n } 次复习
   *[other] { $n } 次复习
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } 分钟
   *[other] { $formatted } 分钟
}
reports-pacer-cards = { $n ->
    [one] { $n } 张卡片
   *[other] { $n } 张卡片
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } 次巩固复习
   *[other] { $n } 次巩固复习
}
reports-pacer-workload-line = 每天约 { $reviews } 和 { $minutes }；若不再复习，{ $volatile_cards } 将跌破 90 %，最后阶段约需 { $consolidation_reviews }。
reports-cog-bin-plus = { $start }+ 秒
reports-cog-scatter-zero = 0 秒
reports-cog-scatter-words-top = { $top } 秒 词数
reports-cog-scatter-answer-top = { $top } 秒 作答
reports-forecast-days-range = 第 { $from }-{ $to } 天
reports-forecast-unit-reviews = 次复习
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = 新卡 { $new }、学习中 { $learning }、较新 { $young }、成熟 { $mature }；常规 { $typical }，在轻松或繁忙情况下为 { $low } 至 { $high } { $unit }
reports-exp-compute-failed = 无法计算表现数据：{ $error }
reports-drill-busy = 请先完成或停止当前练习。
reports-compute-failed = 无法计算报告：{ $error }
reports-retention-updated = 目标记忆保留率已更改；正在重新计算报告。
reports-retention-update-failed = 无法更改目标记忆保留率：{ $error }
reports-csv-no-folder = 未选择任何文件夹，因此未写入报告。
