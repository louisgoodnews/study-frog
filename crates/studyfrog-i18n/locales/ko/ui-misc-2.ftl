# Draft translation (ko), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (제목 없음)
ui-misc-grade-choice-line = 답안이 { $pct } %를 받았습니다({ $rule }). 추천 평가: { $rating }.
ui-misc-console-script-text-a11y = 스크립트 텍스트
ui-misc-console-error-end = 끝부분
ui-misc-console-error-line = { $line }행
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }초  { $text }
ui-misc-console-line-command = { $time }초  › { $text }
ui-misc-console-line-error = { $time }초  오류: { $text }
ui-misc-console-line-event = { $time }초  이벤트 { $text }
ui-misc-console-line-script = { $time }초  + { $text }
ui-misc-console-line-stdout = { $time }초  stdout: { $text }
ui-misc-console-line-stderr = { $time }초  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] 프롬프트 { $n }개를 { $folder }에 저장했습니다.
   *[other] 프롬프트 { $n }개를 { $folder }에 저장했습니다.
}
ui-misc-prompts-not-text = { $name }은(는) 텍스트 파일이 아닙니다. PDF의 경우 먼저 텍스트를 .txt 파일에 복사하세요.
ui-misc-prompts-file-empty = { $name }이(가) 비어 있습니다.
ui-misc-run-progress-base = { $done } 완료 · { $open } 남음
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1회 반복)
   *[other] { $base } ({ $n }회 반복)
}
ui-misc-clock-one-min = 1분 남음
ui-misc-clock-ten-sec = 10초 남음
ui-misc-clock-time-used = 사용 시간 { $time }
ui-misc-run-time-line = { $pacing }, 사용 시간 { $used }
ui-misc-run-time-line-rate = { $pacing }, 사용 시간 { $used }, 분당 { $rate }개 응답
ui-misc-contrast-range-error = 대조 연습을 위해 { $lo }~{ $hi }개 항목을 선택하세요.
ui-misc-contrast-saved = 구분 내용을 { $targets }에 저장했습니다.
ui-misc-focus-break-over = 휴식 시간이 끝났습니다.
ui-misc-focus-recorded = { $minutes }분 집중 블록을 기록했습니다. 오늘 총 { $today }분입니다.
ui-misc-focus-recorded-towards = "{ $title }"에 대한 { $minutes }분 집중 블록을 기록했습니다. 오늘 총 { $today }분입니다.
ui-misc-focus-record-failed = 집중 블록을 기록할 수 없습니다: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n }분 집중 세션.
   *[other] { $n }분 집중 세션.
}
ui-misc-tutorial-step-1-title = 덱 만들기
ui-misc-tutorial-step-1-text = 덱에는 한 과목에서 배우는 내용이 담깁니다. 상단 막대에서 "+ Create"를 누르고 유형으로 덱을 선택한 다음 이름을 지정해 만드세요.
ui-misc-tutorial-step-2-title = 카드 만들기
ui-misc-tutorial-step-2-text = 다시 "+ Create"를 누르고 유형을 카드로 둔 채 상위 항목으로 내 덱을 선택하고 앞면에 질문, 뒷면에 답을 적으세요.
ui-misc-tutorial-step-3-title = 복습하기
ui-misc-tutorial-step-3-text = 덱을 선택해 복습을 시작하고 스페이스바를 눌러 답을 확인한 뒤 얼마나 잘 알았는지 1부터 4까지 평가하세요.
ui-misc-tutorial-step-4-title = 세션 계획하기
ui-misc-tutorial-step-4-text = 달력에서 날짜를 고르고 덱에 대한 학습 세션을 추가하면 StudyFrog가 알려줍니다.
ui-misc-run-compare-failed = 답안을 비교할 수 없습니다: { $error }
ui-misc-run-exam-compare-failed = 답안을 비교할 수 없어 0점으로 처리합니다: { $error }
ui-misc-run-rerate-failed = 평가를 변경할 수 없습니다: { $error }
ui-misc-run-format-fit-failed = 서식 비교를 읽을 수 없습니다: { $error }
ui-misc-run-save-step-failed = 진행 상황을 저장할 수 없습니다: { $error }
ui-misc-run-start-failed = 실행을 시작할 수 없습니다: { $error }
ui-misc-run-load-item-failed = 항목을 불러올 수 없습니다: { $error }
ui-misc-run-item-unloaded = (이 항목을 불러올 수 없습니다: { $error })
ui-misc-search-failed = 검색에 실패했습니다: { $error }
ui-misc-console-exported = 콘솔 로그를 { $path }에 기록했습니다.
ui-misc-console-export-failed = 콘솔 로그를 기록할 수 없습니다: { $error }
ui-misc-jobs-load-failed = 작업을 읽을 수 없습니다: { $error }
ui-misc-jobs-saved = 저장되었습니다. 새 설정은 다음 실행부터 적용됩니다.
ui-misc-jobs-need-name-script = 새 작업에는 이름과 스크립트가 필요합니다.
ui-misc-jobs-duplicate = { $name }이라는 작업이 이미 있습니다.
ui-misc-jobs-added = 추가되었습니다. 일정이나 이벤트를 설정한 뒤 저장하세요.
ui-misc-help-need-vault = 먼저 보관함을 여세요. 사용자 전용 도움말 페이지가 그 안에 보관됩니다.
ui-misc-help-default-page-name = 내 페이지
ui-misc-help-fallback-title = 페이지
ui-misc-help-copy-name = { $title } (내 사본)
ui-misc-help-saved = "{ $name }"을(를) 저장했습니다.
ui-misc-help-deleted = 페이지를 삭제했습니다.
ui-misc-help-delete-failed = 페이지를 삭제할 수 없습니다: { $error }
ui-misc-help-unknown-link = "{ $target }"이라는 도움말 페이지가 없습니다.
ui-misc-help-load-failed = 도움말 페이지를 읽을 수 없습니다: { $error }
ui-misc-poll-failed = 보관함 확인에 실패했습니다: { $error }
ui-misc-studio-opened = { $path } 열림
ui-misc-studio-open-failed = { $path } 열기에 실패했습니다: { $error }
ui-misc-studio-saved = 스크립트를 { $path }에 저장했습니다
ui-misc-studio-save-failed = 스크립트 저장에 실패했습니다: { $error }
ui-misc-studio-result = 결과: { $value }
ui-misc-studio-error = 스크립트 오류: { $error }
ui-misc-jobs-reading = 작업을 읽는 중…
ui-misc-console-cut = … (잘림)
ui-misc-console-script-finished = 완료됨
ui-misc-console-script-timeout = 제한 시간을 초과했습니다
ui-misc-console-script-failed = 실패함 (종료 코드 { $code })
ui-misc-console-script-line = 스크립트 { $job } { $how }
ui-misc-choice-no-item = 선택 항목 없이 선택 메시지가 도착했습니다
ui-misc-choice-already-answered = 이미 응답한 선택입니다
ui-misc-choice-bad-options = 선택한 옵션이 항목과 맞지 않습니다
ui-misc-choice-bad-option-num = 옵션 { $number }은(는) 카드에 없습니다
ui-misc-choice-nothing-chosen = 아무것도 선택하지 않고 제출을 요청했습니다
ui-misc-nav-need-vault = { $screen } 화면에는 열린 보관함이 필요합니다
ui-misc-console-script-started = { $job } 시작됨; 끝나면 출력이 표시됩니다
ui-misc-jobs-access-read = 읽기
ui-misc-jobs-access-write = 쓰기
ui-misc-jobs-access-destructive = 파괴적
ui-misc-canvas-badge-card = 카드
ui-misc-canvas-badge-note = 노트
ui-misc-canvas-badge-text = 텍스트
