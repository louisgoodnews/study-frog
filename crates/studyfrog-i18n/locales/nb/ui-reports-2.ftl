# Draft translation (nb), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = I rute: { $pct } % av kortene ville være på 90 % gjenkalling på dagen.
reports-pacer-behind = På etterskudd: bare { $pct } % av kortene ville være på 90 % gjenkalling på dagen; studer mer hver dag eller start tidligere.
reports-pacer-exam-line = { $n ->
    [one] { $title }: eksamen { $date }, om { $n } dag.
   *[other] { $title }: eksamen { $date }, om { $n } dager.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } nytt kort
   *[other] { $n } nye kort
}
reports-pacer-days = { $n ->
    [one] { $n } dag
   *[other] { $n } dager
}
reports-pacer-study-line = Start med { $new_cards } om dagen i { $study_days } ({ $unseen } aldri sett), og hold de siste { $rest_days } til konsolidering.
reports-pacer-reviews = { $n ->
    [one] { $n } repetisjon
   *[other] { $n } repetisjoner
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minutt
   *[other] { $formatted } minutter
}
reports-pacer-cards = { $n ->
    [one] { $n } kort
   *[other] { $n } kort
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } konsolideringsrepetisjon
   *[other] { $n } konsolideringsrepetisjoner
}
reports-pacer-workload-line = Omtrent { $reviews } og { $minutes } om dagen; { $volatile_cards } ville falle under 90 % uten en ny repetisjon, omtrent { $consolidation_reviews } mot slutten.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s ord
reports-cog-scatter-answer-top = { $top } s svar
reports-forecast-days-range = Dager { $from }-{ $to }
reports-forecast-unit-reviews = repetisjoner
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = nye { $new }, lærer { $learning }, unge { $young }, modne { $mature }; typisk { $typical }, { $low } til { $high } { $unit } i en rolig eller travel fremtid
reports-exp-compute-failed = Kunne ikke beregne ytelsen: { $error }
reports-drill-busy = Fullfør eller stopp den gjeldende økten først.
reports-compute-failed = Kunne ikke beregne rapportene: { $error }
reports-retention-updated = Ønsket gjenkalling ble endret; rapportene beregnes på nytt.
reports-retention-update-failed = Kunne ikke endre ønsket gjenkalling: { $error }
reports-csv-no-folder = Ingen mappe ble valgt, så rapporten ble ikke skrevet.
