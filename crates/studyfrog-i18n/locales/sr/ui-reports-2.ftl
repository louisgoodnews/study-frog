# Draft translation (sr), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = По плану: { $pct } % картица би на дан испита имало 90 % присећања.
reports-pacer-behind = У заостатку: само { $pct } % картица би на дан испита имало 90 % присећања; учите више сваког дана или почните раније.
reports-pacer-exam-line = { $n ->
    [one] { $title }: испит { $date }, за { $n } дан.
   *[other] { $title }: испит { $date }, за { $n } дана.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } нова картица
   *[other] { $n } нових картица
}
reports-pacer-days = { $n ->
    [one] { $n } дан
   *[other] { $n } дана
}
reports-pacer-study-line = Почните са { $new_cards } дневно током { $study_days } ({ $unseen } никада виђених), па последњих { $rest_days } оставите за учвршћивање.
reports-pacer-reviews = { $n ->
    [one] { $n } понављање
   *[other] { $n } понављања
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } минут
   *[other] { $formatted } минута
}
reports-pacer-cards = { $n ->
    [one] { $n } картица
   *[other] { $n } картица
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } понављање за учвршћивање
   *[other] { $n } понављања за учвршћивање
}
reports-pacer-workload-line = Око { $reviews } и { $minutes } дневно; { $volatile_cards } би пало испод 90 % без још једног понављања, око { $consolidation_reviews } на крају.
reports-cog-bin-plus = { $start }+ с
reports-cog-scatter-zero = 0 с
reports-cog-scatter-words-top = { $top } с речи
reports-cog-scatter-answer-top = { $top } с одговор
reports-forecast-days-range = Дани { $from }-{ $to }
reports-forecast-unit-reviews = понављања
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = нове { $new }, у учењу { $learning }, младе { $young }, зреле { $mature }; уобичајено { $typical }, { $low } до { $high } { $unit } у мирној или напорној будућности
reports-exp-compute-failed = Учинак није могуће израчунати: { $error }
reports-drill-busy = Прво довршите или зауставите тренутно покретање.
reports-compute-failed = Извештаје није могуће израчунати: { $error }
reports-retention-updated = Жељено памћење је промењено; извештаји се поново рачунају.
reports-retention-update-failed = Жељено памћење није могуће променити: { $error }
reports-csv-no-folder = Није изабрана ниједна фасцикла, па извештај није записан.
