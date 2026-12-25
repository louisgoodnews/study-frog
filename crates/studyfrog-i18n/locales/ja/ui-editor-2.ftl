# Draft translation (ja), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = 表: 列数 × 本体行数
ui-editor-macro-toc-help = ノートの目次
ui-editor-macro-code-help = 言語指定付きコードブロック
ui-editor-macro-quote-help = 引用
ui-editor-macro-image-help = 追加する画像を選択
ui-editor-macro-color-help = 色付きテキスト
ui-editor-macro-rule-help = 水平区切り線 (---)
ui-editor-macro-header-help = レベル付きセクション見出し
ui-editor-macro-h-help = 見出しの省略形
ui-editor-macro-arrow-right-help = 右矢印 (->)
ui-editor-macro-arrow-right-short-help = 右矢印の省略形
ui-editor-macro-arrow-left-help = 左矢印 (<-)
ui-editor-macro-arrow-left-short-help = 左矢印の省略形
ui-editor-macro-hide-help = 隠し解答ドロワー
ui-editor-macro-spoiler-help = 折りたたみ式スポイラー
ui-editor-macro-panel-help = 注意書きまたは警告ブロック
ui-editor-macro-callout-help = コールアウトブロック
ui-editor-macro-link-help = Markdownリンクテンプレート
ui-editor-macro-bold-help = 太字テキスト (**text**)
ui-editor-macro-b-help = 太字テキストの省略形
ui-editor-macro-italic-help = 斜体テキスト (*text*)
ui-editor-macro-i-help = 斜体テキストの省略形
ui-editor-macro-graph-help = Mermaidフローチャート図テンプレート
ui-editor-link-missing = 「{ $target }」というタイトルの項目はありません。
ui-editor-link-failed = リンクをたどれませんでした: { $error }
ui-editor-open-failed = 開けませんでした: { $error }
ui-editor-format-fit-failed = 形式適合を読み取れませんでした: { $error }
ui-editor-backlinks-failed = リンクを見つけられませんでした: { $error }
ui-editor-graph-load-failed = グラフを読み込めませんでした: { $error }
ui-editor-learn-need-save-report = レポートを読む前にモードを保存してください。
ui-editor-learn-report-failed = レポートを読み取れませんでした: { $error }
ui-editor-learn-list-failed = モードを一覧表示できませんでした: { $error }
ui-editor-learn-open-failed = モードを開けませんでした: { $error }
ui-editor-learn-fix-first = 保存されませんでした: 先に下記の項目を修正してください。
ui-editor-learn-need-save-run = 実行する前にモードを保存してください。
ui-editor-canvas-new-note-label = 新規ノート
ui-editor-canvas-parse-failed = { $path } を読み取れないため変更しませんでした: { $error }
ui-editor-canvas-undo-plain = キャンバスを変更しました
ui-editor-canvas-undo-stack = { $stack } のキャンバスを変更しました
ui-editor-canvas-save-failed = { $stack } のキャンバスを保存できませんでした: { $error }。レイアウトは保持されています。次回の編集で再試行します。
ui-editor-canvas-node-fallback = ノード { $id }
ui-editor-canvas-preview-type = **種類**: { $kind }
ui-editor-canvas-preview-item-id = **項目 ID**: `{ $item_id }`
ui-editor-canvas-preview-pos = **位置**: ({ $x }, { $y })
ui-editor-val-empty-title = タイトルは空にできません
ui-editor-val-field-title = タイトル
ui-editor-val-field-desc = 説明
ui-editor-val-single-line = { $what } は制御文字を含まない1行でなければなりません
ui-editor-val-field-tag = タグ
ui-editor-conflict-flush = ファイルは StudyFrog の外部で変更されました。先に「ディスクから再読み込み」または「自分の変更を保持」を使用してください。
ui-editor-learn-need-name = モードに名前を付けてください
ui-editor-learn-need-start = グラフに開始ノードがありません
ui-editor-learn-report-runs = { $n ->
    [one] { $n } 回の実行
   *[other] { $n } 回の実行
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } 個の項目
   *[other] { $n } 個の項目
}
ui-editor-learn-report-counts = { $runs }（{ $finished } 回完了）、{ $items }に到達。
