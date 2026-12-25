# Draft translation (uk), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = За графіком: { $pct } % карток мали б 90 % пригадування в день іспиту.
reports-pacer-behind = Відставання: лише { $pct } % карток мали б 90 % пригадування в день іспиту; займайтеся більше щодня або почніть раніше.
reports-pacer-exam-line = { $n ->
    [one] { $title }: іспит { $date }, через { $n } день.
   *[other] { $title }: іспит { $date }, через { $n } дн.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } нова картка
   *[other] { $n } нових карток
}
reports-pacer-days = { $n ->
    [one] { $n } день
   *[other] { $n } дн.
}
reports-pacer-study-line = Починайте з { $new_cards } на день протягом { $study_days } ({ $unseen } ще не переглянуто), а останні { $rest_days } залиште для закріплення.
reports-pacer-reviews = { $n ->
    [one] { $n } повторення
   *[other] { $n } повторень
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } хвилина
   *[other] { $formatted } хв.
}
reports-pacer-cards = { $n ->
    [one] { $n } картка
   *[other] { $n } карток
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } закріплювальне повторення
   *[other] { $n } закріплювальних повторень
}
reports-pacer-workload-line = Приблизно { $reviews } і { $minutes } на день; { $volatile_cards } впали б нижче 90 % без ще одного повторення, приблизно { $consolidation_reviews } наприкінці.
reports-cog-bin-plus = { $start }+ с
reports-cog-scatter-zero = 0 с
reports-cog-scatter-words-top = { $top } с слова
reports-cog-scatter-answer-top = { $top } с відповідь
reports-forecast-days-range = Дні { $from }–{ $to }
reports-forecast-unit-reviews = повторень
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = нові { $new }, у навчанні { $learning }, молоді { $young }, зрілі { $mature }; типово { $typical }, від { $low } до { $high } { $unit } за низького або високого навантаження
reports-exp-compute-failed = Не вдалося обчислити показники: { $error }
reports-drill-busy = Спочатку завершіть або зупиніть поточний запуск.
reports-compute-failed = Не вдалося обчислити звіти: { $error }
reports-retention-updated = Бажане запам'ятовування змінено; звіти перераховуються.
reports-retention-update-failed = Не вдалося змінити бажане запам'ятовування: { $error }
reports-csv-no-folder = Теку не вибрано, тому звіт не записано.
