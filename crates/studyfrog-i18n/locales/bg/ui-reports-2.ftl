# Draft translation (bg), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = По план: { $pct } % от картите биха имали 90 % припомняне в деня на изпита.
reports-pacer-behind = Изоставане: само { $pct } % от картите биха имали 90 % припомняне в деня на изпита; учете повече всеки ден или започнете по-рано.
reports-pacer-exam-line = { $n ->
    [one] { $title }: изпит на { $date }, след { $n } ден.
   *[other] { $title }: изпит на { $date }, след { $n } дни.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } нова карта
   *[other] { $n } нови карти
}
reports-pacer-days = { $n ->
    [one] { $n } ден
   *[other] { $n } дни
}
reports-pacer-study-line = Започнете с { $new_cards } на ден за { $study_days } ({ $unseen } невиждани досега), а последните { $rest_days } запазете за затвърждаване.
reports-pacer-reviews = { $n ->
    [one] { $n } преговор
   *[other] { $n } преговора
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } минута
   *[other] { $formatted } минути
}
reports-pacer-cards = { $n ->
    [one] { $n } карта
   *[other] { $n } карти
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } преговор за затвърждаване
   *[other] { $n } преговора за затвърждаване
}
reports-pacer-workload-line = Около { $reviews } и { $minutes } на ден; { $volatile_cards } биха паднали под 90 % без още един преговор, около { $consolidation_reviews } накрая.
reports-cog-bin-plus = { $start }+ с
reports-cog-scatter-zero = 0 с
reports-cog-scatter-words-top = { $top } с думи
reports-cog-scatter-answer-top = { $top } с отговор
reports-forecast-days-range = Дни { $from }-{ $to }
reports-forecast-unit-reviews = преговори
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = нови { $new }, в учене { $learning }, млади { $young }, зрели { $mature }; обичайно { $typical }, { $low } до { $high } { $unit } при спокойно или натоварено бъдеще
reports-exp-compute-failed = Представянето не можа да се изчисли: { $error }
reports-drill-busy = Първо завършете или спрете текущия опит.
reports-compute-failed = Отчетите не можаха да се изчислят: { $error }
reports-retention-updated = Желаното запомняне беше променено; отчетите се преизчисляват.
reports-retention-update-failed = Желаното запомняне не можа да се промени: { $error }
reports-csv-no-folder = Не беше избрана папка, затова отчетът не беше записан.
