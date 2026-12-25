# Draft translation (ru), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = По графику: { $pct } % карточек имели бы 90 % запоминания в день экзамена.
reports-pacer-behind = Отставание: только { $pct } % карточек имели бы 90 % запоминания в день экзамена; занимайтесь больше каждый день или начните раньше.
reports-pacer-exam-line = { $n ->
    [one] { $title }: экзамен { $date }, через { $n } день.
   *[other] { $title }: экзамен { $date }, через { $n } дн.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } новая карточка
   *[other] { $n } новых карточек
}
reports-pacer-days = { $n ->
    [one] { $n } день
   *[other] { $n } дн.
}
reports-pacer-study-line = Начинайте с { $new_cards } в день на протяжении { $study_days } ({ $unseen } ещё не просмотрено), а последние { $rest_days } оставьте на закрепление.
reports-pacer-reviews = { $n ->
    [one] { $n } повторение
   *[other] { $n } повторений
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } минута
   *[other] { $formatted } мин.
}
reports-pacer-cards = { $n ->
    [one] { $n } карточка
   *[other] { $n } карточек
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } закрепляющее повторение
   *[other] { $n } закрепляющих повторений
}
reports-pacer-workload-line = Около { $reviews } и { $minutes } в день; { $volatile_cards } упали бы ниже 90 % без ещё одного повторения, около { $consolidation_reviews } в конце.
reports-cog-bin-plus = { $start }+ с
reports-cog-scatter-zero = 0 с
reports-cog-scatter-words-top = { $top } с слова
reports-cog-scatter-answer-top = { $top } с ответ
reports-forecast-days-range = Дни { $from }–{ $to }
reports-forecast-unit-reviews = повторений
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = новые { $new }, изучаемые { $learning }, молодые { $young }, зрелые { $mature }; обычно { $typical }, от { $low } до { $high } { $unit } при низкой или высокой нагрузке
reports-exp-compute-failed = Не удалось рассчитать показатели: { $error }
reports-drill-busy = Сначала завершите или остановите текущий запуск.
reports-compute-failed = Не удалось рассчитать отчёты: { $error }
reports-retention-updated = Желаемая запоминаемость изменена; отчёты пересчитываются.
reports-retention-update-failed = Не удалось изменить желаемую запоминаемость: { $error }
reports-csv-no-folder = Папка не выбрана, поэтому отчёт не был записан.
