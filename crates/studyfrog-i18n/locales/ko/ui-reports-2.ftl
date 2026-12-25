# Draft translation (ko), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = 순조로움: 시험일에 카드의 { $pct } %가 90 % 회상률을 유지할 것으로 예상됩니다.
reports-pacer-behind = 지연됨: 시험일에 카드의 { $pct } %만 90 % 회상률에 도달할 것으로 예상됩니다. 매일 더 많이 학습하거나 더 일찍 시작하세요.
reports-pacer-exam-line = { $n ->
    [one] { $title }: { $date } 시험, { $n }일 후.
   *[other] { $title }: { $date } 시험, { $n }일 후.
}
reports-pacer-new-cards = { $n ->
    [one] 새 카드 { $n }장
   *[other] 새 카드 { $n }장
}
reports-pacer-days = { $n ->
    [one] { $n }일
   *[other] { $n }일
}
reports-pacer-study-line = { $study_days } 동안 하루 { $new_cards }씩 시작하고({ $unseen }장 미학습), 마지막 { $rest_days }은 다지기에 사용하세요.
reports-pacer-reviews = { $n ->
    [one] 복습 { $n }회
   *[other] 복습 { $n }회
}
reports-pacer-minutes = { $n ->
    [one] { $formatted }분
   *[other] { $formatted }분
}
reports-pacer-cards = { $n ->
    [one] 카드 { $n }장
   *[other] 카드 { $n }장
}
reports-pacer-consolidation-reviews = { $n ->
    [one] 다지기 복습 { $n }회
   *[other] 다지기 복습 { $n }회
}
reports-pacer-workload-line = 하루 약 { $reviews } 및 { $minutes }; 추가 복습이 없으면 { $volatile_cards }가 90 % 아래로 떨어지며, 마지막에 약 { $consolidation_reviews }가 필요합니다.
reports-cog-bin-plus = { $start }+초
reports-cog-scatter-zero = 0초
reports-cog-scatter-words-top = { $top }초 단어
reports-cog-scatter-answer-top = { $top }초 응답
reports-forecast-days-range = { $from }-{ $to }일차
reports-forecast-unit-reviews = 복습
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = 새 카드 { $new }, 학습 중 { $learning }, 초기 { $young }, 숙달 { $mature }; 보통 { $typical }, 한산하거나 바쁜 날 기준 { $low }~{ $high } { $unit }
reports-exp-compute-failed = 수행도를 계산할 수 없습니다: { $error }
reports-drill-busy = 먼저 현재 실행을 완료하거나 중지하세요.
reports-compute-failed = 보고서를 계산할 수 없습니다: { $error }
reports-retention-updated = 목표 기억 유지율이 변경되어 보고서를 다시 계산하고 있습니다.
reports-retention-update-failed = 목표 기억 유지율을 변경할 수 없습니다: { $error }
reports-csv-no-folder = 폴더가 선택되지 않아 보고서가 작성되지 않았습니다.
