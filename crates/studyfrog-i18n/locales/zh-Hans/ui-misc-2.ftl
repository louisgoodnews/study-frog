# Draft translation (zh-Hans), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = （无标题）
ui-misc-grade-choice-line = 你的答案得分 { $pct } %（{ $rule }）。建议评分：{ $rating }。
ui-misc-console-script-text-a11y = 脚本文本
ui-misc-console-error-end = 在末尾
ui-misc-console-error-line = 第 { $line } 行
ui-misc-console-error-detail = { $where }：{ $message }
ui-misc-console-line-plain = { $time }秒  { $text }
ui-misc-console-line-command = { $time }秒  › { $text }
ui-misc-console-line-error = { $time }秒  错误：{ $text }
ui-misc-console-line-event = { $time }秒  事件 { $text }
ui-misc-console-line-script = { $time }秒  + { $text }
ui-misc-console-line-stdout = { $time }秒  stdout：{ $text }
ui-misc-console-line-stderr = { $time }秒  stderr：{ $text }
ui-misc-prompts-exported = { $n ->
    [one] 已将 { $n } 个提示词保存到 { $folder }。
   *[other] 已将 { $n } 个提示词保存到 { $folder }。
}
ui-misc-prompts-not-text = { $name } 不是文本文件。对于 PDF，请先将其文本复制到 .txt 文件中。
ui-misc-prompts-file-empty = { $name } 为空。
ui-misc-run-progress-base = 已完成 { $done } · 剩余 { $open }
ui-misc-run-progress-repeats = { $n ->
    [one] { $base }（1 次重复）
   *[other] { $base }（{ $n } 次重复）
}
ui-misc-clock-one-min = 还剩一分钟
ui-misc-clock-ten-sec = 还剩十秒
ui-misc-clock-time-used = 已用时间 { $time }
ui-misc-run-time-line = { $pacing }，已用 { $used }
ui-misc-run-time-line-rate = { $pacing }，已用 { $used }，每分钟 { $rate } 次作答
ui-misc-contrast-range-error = 请选择 { $lo } 到 { $hi } 个条目进行对比练习。
ui-misc-contrast-saved = 已将辨析保存至 { $targets }。
ui-misc-focus-break-over = 休息结束了。
ui-misc-focus-recorded = 已记录 { $minutes } 分钟专注时段；今日共 { $today } 分钟。
ui-misc-focus-recorded-towards = 已为“{ $title }”记录 { $minutes } 分钟专注时段；今日共 { $today } 分钟。
ui-misc-focus-record-failed = 无法记录专注时段：{ $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } 分钟的专注会话。
   *[other] { $n } 分钟的专注会话。
}
ui-misc-tutorial-step-1-title = 创建一个牌组
ui-misc-tutorial-step-1-text = 牌组存放你为某一学科学习的内容。点击顶部栏的“+ Create”，类型选择牌组，输入名称并创建。
ui-misc-tutorial-step-2-title = 创建一张卡片
ui-misc-tutorial-step-2-text = 再次点击“+ Create”，类型保持为卡片，选择你的牌组作为父级，并在正面写下问题、背面写下答案。
ui-misc-tutorial-step-3-title = 练习卡片
ui-misc-tutorial-step-3-text = 选择你的牌组并开始练习，按空格键查看答案，并用 1 到 4 评分来记录你的掌握程度。
ui-misc-tutorial-step-4-title = 规划学习会话
ui-misc-tutorial-step-4-text = 在日历中选定一天并为你的牌组添加学习会话，这样 StudyFrog 就会提醒你。
ui-misc-run-compare-failed = 无法比对你的回答：{ $error }
ui-misc-run-exam-compare-failed = 无法比对某条回答；计为 0 分：{ $error }
ui-misc-run-rerate-failed = 无法更改评分：{ $error }
ui-misc-run-format-fit-failed = 无法读取格式比对：{ $error }
ui-misc-run-save-step-failed = 无法保存你的进度：{ $error }
ui-misc-run-start-failed = 无法开始练习：{ $error }
ui-misc-run-load-item-failed = 无法加载条目：{ $error }
ui-misc-run-item-unloaded = （此条目无法加载：{ $error }）
ui-misc-search-failed = 搜索失败：{ $error }
ui-misc-console-exported = 控制台日志已写入 { $path }。
ui-misc-console-export-failed = 无法写入控制台日志：{ $error }
ui-misc-jobs-load-failed = 无法读取任务：{ $error }
ui-misc-jobs-saved = 已保存。新设置将在下次运行时生效。
ui-misc-jobs-need-name-script = 新任务需要名称和脚本。
ui-misc-jobs-duplicate = 名为 { $name } 的任务已存在。
ui-misc-jobs-added = 已添加。请设置其计划或事件，然后保存。
ui-misc-help-need-vault = 请先打开一个知识库：你自己的帮助页面存放在其中。
ui-misc-help-default-page-name = 我的页面
ui-misc-help-fallback-title = 页面
ui-misc-help-copy-name = { $title }（我的副本）
ui-misc-help-saved = 已保存“{ $name }”。
ui-misc-help-deleted = 页面已删除。
ui-misc-help-delete-failed = 无法删除页面：{ $error }
ui-misc-help-unknown-link = 没有名为“{ $target }”的帮助页面。
ui-misc-help-load-failed = 无法读取你的帮助页面：{ $error }
ui-misc-poll-failed = 检查知识库失败：{ $error }
ui-misc-studio-opened = 已打开 { $path }
ui-misc-studio-open-failed = 无法打开 { $path }：{ $error }
ui-misc-studio-saved = 已将脚本保存至 { $path }
ui-misc-studio-save-failed = 无法保存脚本：{ $error }
ui-misc-studio-result = 结果：{ $value }
ui-misc-studio-error = 脚本错误：{ $error }
ui-misc-jobs-reading = 正在读取任务…
ui-misc-console-cut = …（已截断）
ui-misc-console-script-finished = 已完成
ui-misc-console-script-timeout = 已超时
ui-misc-console-script-failed = 失败（退出码 { $code }）
ui-misc-console-script-line = 脚本 { $job } { $how }
ui-misc-choice-no-item = 收到选择消息但没有选择条目
ui-misc-choice-already-answered = 该选择已作答
ui-misc-choice-bad-options = 所选选项与条目不匹配
ui-misc-choice-bad-option-num = 选项 { $number } 不在该卡片上
ui-misc-choice-nothing-chosen = 未选择任何内容就请求了提交
ui-misc-nav-need-vault = { $screen } 页面需要打开一个知识库
ui-misc-console-script-started = 已启动 { $job }；完成后将显示输出
ui-misc-jobs-access-read = 读取
ui-misc-jobs-access-write = 写入
ui-misc-jobs-access-destructive = 破坏性
ui-misc-canvas-badge-card = 卡片
ui-misc-canvas-badge-note = 笔记
ui-misc-canvas-badge-text = 文本
