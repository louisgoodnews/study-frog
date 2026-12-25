# Draft translation (ja), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = 順調: 試験日にカードの { $pct } % が 90 % の記憶率に達する見込みです。
reports-pacer-behind = 遅れ: 試験日に 90 % の記憶率に達するカードは { $pct } % のみです。1日の学習量を増やすか、早めに始めてください。
reports-pacer-exam-line = { $n ->
    [one] { $title }: { $date } に試験、あと { $n } 日。
   *[other] { $title }: { $date } に試験、あと { $n } 日。
}
reports-pacer-new-cards = { $n ->
    [one] 新規カード { $n } 枚
   *[other] 新規カード { $n } 枚
}
reports-pacer-days = { $n ->
    [one] { $n } 日間
   *[other] { $n } 日間
}
reports-pacer-study-line = { $study_days }、1日あたり { $new_cards } で始め（未学習 { $unseen } 枚）、最後の { $rest_days } を定着のために残してください。
reports-pacer-reviews = { $n ->
    [one] 復習 { $n } 回
   *[other] 復習 { $n } 回
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } 分
   *[other] { $formatted } 分
}
reports-pacer-cards = { $n ->
    [one] カード { $n } 枚
   *[other] カード { $n } 枚
}
reports-pacer-consolidation-reviews = { $n ->
    [one] 定着復習 { $n } 回
   *[other] 定着復習 { $n } 回
}
reports-pacer-workload-line = 1日あたり約 { $reviews }・{ $minutes }。追加の復習がないと { $volatile_cards } が 90 % を下回り、終盤に約 { $consolidation_reviews } が必要になります。
reports-cog-bin-plus = { $start }+ 秒
reports-cog-scatter-zero = 0 秒
reports-cog-scatter-words-top = { $top } 秒 単語
reports-cog-scatter-answer-top = { $top } 秒 解答
reports-forecast-days-range = { $from }〜{ $to } 日目
reports-forecast-unit-reviews = 回
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = 新規 { $new }、学習中 { $learning }、定着前 { $young }、定着済み { $mature }。通常 { $typical }、負荷が低いまたは忙しい場合 { $low }〜{ $high } { $unit }
reports-exp-compute-failed = 達成度を計算できませんでした: { $error }
reports-drill-busy = 先に現在の実行を終了または停止してください。
reports-compute-failed = レポートを計算できませんでした: { $error }
reports-retention-updated = 目標定着率を変更しました。レポートを再計算しています。
reports-retention-update-failed = 目標定着率を変更できませんでした: { $error }
reports-csv-no-folder = フォルダーが選択されなかったため、レポートは書き込まれませんでした。
