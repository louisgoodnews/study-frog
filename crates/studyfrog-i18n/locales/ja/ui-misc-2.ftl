# Draft translation (ja), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = （無題）
ui-misc-grade-choice-line = あなたの解答は { $pct } % を獲得しました（{ $rule }）。推奨評価: { $rating }。
ui-misc-console-script-text-a11y = スクリプト本文
ui-misc-console-error-end = 末尾
ui-misc-console-error-line = { $line } 行目
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }秒  { $text }
ui-misc-console-line-command = { $time }秒  › { $text }
ui-misc-console-line-error = { $time }秒  エラー: { $text }
ui-misc-console-line-event = { $time }秒  イベント { $text }
ui-misc-console-line-script = { $time }秒  + { $text }
ui-misc-console-line-stdout = { $time }秒  stdout: { $text }
ui-misc-console-line-stderr = { $time }秒  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] { $n } 件のプロンプトを { $folder } に保存しました。
   *[other] { $n } 件のプロンプトを { $folder } に保存しました。
}
ui-misc-prompts-not-text = { $name } はテキストファイルではありません。PDF の場合は先にテキストを .txt ファイルへコピーしてください。
ui-misc-prompts-file-empty = { $name } は空です。
ui-misc-run-progress-base = { $done } 完了 · 残り { $open }
ui-misc-run-progress-repeats = { $n ->
    [one] { $base }（1 回繰り返し）
   *[other] { $base }（{ $n } 回繰り返し）
}
ui-misc-clock-one-min = 残り1分
ui-misc-clock-ten-sec = 残り10秒
ui-misc-clock-time-used = 経過時間 { $time }
ui-misc-run-time-line = { $pacing }、使用時間 { $used }
ui-misc-run-time-line-rate = { $pacing }、使用時間 { $used }、毎分 { $rate } 問
ui-misc-contrast-range-error = 対比ドリルには { $lo }〜{ $hi } 件の項目を選択してください。
ui-misc-contrast-saved = 区別を { $targets } に保存しました。
ui-misc-focus-break-over = 休憩が終わりました。
ui-misc-focus-recorded = { $minutes } 分の集中ブロックを記録しました。今日は合計 { $today } 分です。
ui-misc-focus-recorded-towards = 「{ $title }」の { $minutes } 分の集中ブロックを記録しました。今日は合計 { $today } 分です。
ui-misc-focus-record-failed = 集中ブロックを記録できませんでした: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } 分間の集中セッション。
   *[other] { $n } 分間の集中セッション。
}
ui-misc-tutorial-step-1-title = スタックを作成する
ui-misc-tutorial-step-1-text = スタックには1つの科目で学ぶ内容をまとめます。上部バーの「+ Create」を押し、種類にスタックを選んで名前を付けて作成します。
ui-misc-tutorial-step-2-title = カードを作成する
ui-misc-tutorial-step-2-text = もう一度「+ Create」を押し、種類をカードのままにして親に自分のスタックを選び、表面に質問、裏面に答えを書きます。
ui-misc-tutorial-step-3-title = 復習する
ui-misc-tutorial-step-3-text = スタックを選んで復習を開始し、Spaceキーで答えを見て、どれくらい覚えていたかを1〜4で評価します。
ui-misc-tutorial-step-4-title = セッションを計画する
ui-misc-tutorial-step-4-text = カレンダーで日を選び、スタックの学習セッションを追加すると、StudyFrogがリマインドしてくれます。
ui-misc-run-compare-failed = 回答を比較できませんでした: { $error }
ui-misc-run-exam-compare-failed = 回答を比較できませんでした。0点として扱います: { $error }
ui-misc-run-rerate-failed = 評価を変更できませんでした: { $error }
ui-misc-run-format-fit-failed = 形式比較を読み取れませんでした: { $error }
ui-misc-run-save-step-failed = 進捗を保存できませんでした: { $error }
ui-misc-run-start-failed = 実行を開始できませんでした: { $error }
ui-misc-run-load-item-failed = 項目を読み込めませんでした: { $error }
ui-misc-run-item-unloaded = （この項目を読み込めませんでした: { $error }）
ui-misc-search-failed = 検索に失敗しました: { $error }
ui-misc-console-exported = コンソールログを { $path } に書き込みました。
ui-misc-console-export-failed = コンソールログを書き込めませんでした: { $error }
ui-misc-jobs-load-failed = ジョブを読み取れませんでした: { $error }
ui-misc-jobs-saved = 保存しました。新しい設定は次回の実行から適用されます。
ui-misc-jobs-need-name-script = 新しいジョブには名前とスクリプトが必要です。
ui-misc-jobs-duplicate = { $name } という名前のジョブはすでに存在します。
ui-misc-jobs-added = 追加しました。スケジュールやイベントを設定してから保存してください。
ui-misc-help-need-vault = 先に保管庫を開いてください。独自のヘルプページはその中に保存されます。
ui-misc-help-default-page-name = マイページ
ui-misc-help-fallback-title = ページ
ui-misc-help-copy-name = { $title }（マイコピー）
ui-misc-help-saved = 「{ $name }」を保存しました。
ui-misc-help-deleted = ページを削除しました。
ui-misc-help-delete-failed = ページを削除できませんでした: { $error }
ui-misc-help-unknown-link = 「{ $target }」というヘルプページはありません。
ui-misc-help-load-failed = ヘルプページを読み取れませんでした: { $error }
ui-misc-poll-failed = 保管庫の確認に失敗しました: { $error }
ui-misc-studio-opened = { $path } を開きました
ui-misc-studio-open-failed = { $path } を開けませんでした: { $error }
ui-misc-studio-saved = スクリプトを { $path } に保存しました
ui-misc-studio-save-failed = スクリプトを保存できませんでした: { $error }
ui-misc-studio-result = 結果: { $value }
ui-misc-studio-error = スクリプトエラー: { $error }
ui-misc-jobs-reading = ジョブを読み込んでいます…
ui-misc-console-cut = …（省略）
ui-misc-console-script-finished = 完了
ui-misc-console-script-timeout = タイムアウトを超過しました
ui-misc-console-script-failed = 失敗（終了コード { $code }）
ui-misc-console-script-line = スクリプト { $job } { $how }
ui-misc-choice-no-item = 選択項目を含まない選択メッセージが届きました
ui-misc-choice-already-answered = この選択はすでに回答済みです
ui-misc-choice-bad-options = 選択された選択肢はこの項目に一致しません
ui-misc-choice-bad-option-num = 選択肢 { $number } はカードにありません
ui-misc-choice-nothing-chosen = 何も選択されずに送信が要求されました
ui-misc-nav-need-vault = { $screen } 画面には開かれた保管庫が必要です
ui-misc-console-script-started = { $job } を開始しました。終了後に出力が表示されます
ui-misc-jobs-access-read = 読み取り
ui-misc-jobs-access-write = 書き込み
ui-misc-jobs-access-destructive = 破壊的
ui-misc-canvas-badge-card = カード
ui-misc-canvas-badge-note = ノート
ui-misc-canvas-badge-text = テキスト
