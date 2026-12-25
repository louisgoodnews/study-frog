# Draft translation (ko), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = 표: 본문 행별 열 구성
ui-editor-macro-toc-help = 노트의 목차
ui-editor-macro-code-help = 언어를 지정한 코드 블록
ui-editor-macro-quote-help = 인용구
ui-editor-macro-image-help = 추가할 그림 선택
ui-editor-macro-color-help = 색상 텍스트
ui-editor-macro-rule-help = 가로 구분선 (---)
ui-editor-macro-header-help = 수준이 포함된 섹션 제목
ui-editor-macro-h-help = 줄임말 제목
ui-editor-macro-arrow-right-help = 오른쪽 화살표 (->)
ui-editor-macro-arrow-right-short-help = 오른쪽 화살표 단축형
ui-editor-macro-arrow-left-help = 왼쪽 화살표 (<-)
ui-editor-macro-arrow-left-short-help = 왼쪽 화살표 단축형
ui-editor-macro-hide-help = 숨겨진 정답 서랍
ui-editor-macro-spoiler-help = 접을 수 있는 스포일러
ui-editor-macro-panel-help = 주의 메모 또는 경고 블록
ui-editor-macro-callout-help = 콜아웃 블록
ui-editor-macro-link-help = Markdown 링크 템플릿
ui-editor-macro-bold-help = 굵은 텍스트 (**text**)
ui-editor-macro-b-help = 굵은 텍스트 단축형
ui-editor-macro-italic-help = 기울임꼴 텍스트 (*text*)
ui-editor-macro-i-help = 기울임꼴 텍스트 단축형
ui-editor-macro-graph-help = Mermaid 순서도 다이어그램 템플릿
ui-editor-link-missing = 제목이 "{ $target }"인 항목이 없습니다.
ui-editor-link-failed = 링크를 따라갈 수 없습니다: { $error }
ui-editor-open-failed = 열 수 없습니다: { $error }
ui-editor-format-fit-failed = 서식 적합도를 읽을 수 없습니다: { $error }
ui-editor-backlinks-failed = 링크를 찾을 수 없습니다: { $error }
ui-editor-graph-load-failed = 그래프를 불러올 수 없습니다: { $error }
ui-editor-learn-need-save-report = 보고서를 읽기 전에 모드를 저장하세요.
ui-editor-learn-report-failed = 보고서를 읽을 수 없습니다: { $error }
ui-editor-learn-list-failed = 모드 목록을 가져올 수 없습니다: { $error }
ui-editor-learn-open-failed = 모드를 열 수 없습니다: { $error }
ui-editor-learn-fix-first = 저장되지 않음: 먼저 아래 나열된 문제를 수정하세요.
ui-editor-learn-need-save-run = 실행하기 전에 모드를 저장하세요.
ui-editor-canvas-new-note-label = 새 노트
ui-editor-canvas-parse-failed = { $path }을(를) 읽을 수 없어 변경되지 않았습니다: { $error }
ui-editor-canvas-undo-plain = 캔버스를 변경했습니다
ui-editor-canvas-undo-stack = { $stack }의 캔버스를 변경했습니다
ui-editor-canvas-save-failed = { $stack }의 캔버스를 저장할 수 없습니다: { $error }. 레이아웃은 유지되며 다음 편집 시 다시 시도합니다.
ui-editor-canvas-node-fallback = 노드 { $id }
ui-editor-canvas-preview-type = **유형**: { $kind }
ui-editor-canvas-preview-item-id = **항목 ID**: `{ $item_id }`
ui-editor-canvas-preview-pos = **위치**: ({ $x }, { $y })
ui-editor-val-empty-title = 제목은 비워 둘 수 없습니다
ui-editor-val-field-title = 제목
ui-editor-val-field-desc = 설명
ui-editor-val-single-line = { $what }은(는) 제어 문자 없는 한 줄이어야 합니다
ui-editor-val-field-tag = 태그
ui-editor-conflict-flush = 파일이 StudyFrog 외부에서 변경되었습니다. 먼저 디스크에서 다시 불러오기 또는 내 버전 유지를 사용하세요.
ui-editor-learn-need-name = 모드에 이름을 지정하세요
ui-editor-learn-need-start = 그래프에 시작 노드가 없습니다
ui-editor-learn-report-runs = { $n ->
    [one] { $n }회 실행
   *[other] { $n }회 실행
}
ui-editor-learn-report-items = { $n ->
    [one] { $n }개 항목
   *[other] { $n }개 항목
}
ui-editor-learn-report-counts = { $runs }({ $finished }회 완료), { $items } 도달.
