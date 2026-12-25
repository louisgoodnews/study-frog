# Draft translation (sv), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = I fas: { $pct } % av korten skulle ligga på 90 % hågkomst på dagen.
reports-pacer-behind = Efter: bara { $pct } % av korten skulle ligga på 90 % hågkomst på dagen; studera mer varje dag eller börja tidigare.
reports-pacer-exam-line = { $n ->
    [one] { $title }: prov den { $date }, om { $n } dag.
   *[other] { $title }: prov den { $date }, om { $n } dagar.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } nytt kort
   *[other] { $n } nya kort
}
reports-pacer-days = { $n ->
    [one] { $n } dag
   *[other] { $n } dagar
}
reports-pacer-study-line = Börja med { $new_cards } om dagen i { $study_days } ({ $unseen } aldrig sedda) och spara de sista { $rest_days } till befästning.
reports-pacer-reviews = { $n ->
    [one] { $n } repetition
   *[other] { $n } repetitioner
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minut
   *[other] { $formatted } minuter
}
reports-pacer-cards = { $n ->
    [one] { $n } kort
   *[other] { $n } kort
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } befästningsrepetition
   *[other] { $n } befästningsrepetitioner
}
reports-pacer-workload-line = Cirka { $reviews } och { $minutes } om dagen; { $volatile_cards } skulle falla under 90 % utan en repetition till, cirka { $consolidation_reviews } i slutet.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s ord
reports-cog-scatter-answer-top = { $top } s svar
reports-forecast-days-range = Dagar { $from }-{ $to }
reports-forecast-unit-reviews = repetitioner
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = nya { $new }, lär in { $learning }, unga { $young }, mogna { $mature }; typiskt { $typical }, { $low } till { $high } { $unit } i en lugn eller hektisk framtid
reports-exp-compute-failed = Kunde inte beräkna resultatet: { $error }
reports-drill-busy = Avsluta eller stoppa den aktuella omgången först.
reports-compute-failed = Kunde inte beräkna rapporterna: { $error }
reports-retention-updated = Önskad hågkomst ändrades; rapporterna räknas om.
reports-retention-update-failed = Kunde inte ändra önskad hågkomst: { $error }
reports-csv-no-folder = Ingen mapp valdes, så rapporten skrevs inte.
