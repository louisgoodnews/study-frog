# Draft translation (nl), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = Op schema: { $pct } % van de kaarten zou op de examendag op 90 % herinnering zitten.
reports-pacer-behind = Achter op schema: slechts { $pct } % van de kaarten zou op de examendag op 90 % herinnering zitten; studeer elke dag meer of begin eerder.
reports-pacer-exam-line = { $n ->
    [one] { $title }: examen op { $date }, over { $n } dag.
   *[other] { $title }: examen op { $date }, over { $n } dagen.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } nieuwe kaart
   *[other] { $n } nieuwe kaarten
}
reports-pacer-days = { $n ->
    [one] { $n } dag
   *[other] { $n } dagen
}
reports-pacer-study-line = Begin met { $new_cards } per dag gedurende { $study_days } ({ $unseen } nog niet gezien) en houd de laatste { $rest_days } vrij voor consolidatie.
reports-pacer-reviews = { $n ->
    [one] { $n } herhaling
   *[other] { $n } herhalingen
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minuut
   *[other] { $formatted } minuten
}
reports-pacer-cards = { $n ->
    [one] { $n } kaart
   *[other] { $n } kaarten
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } consolidatieherhaling
   *[other] { $n } consolidatieherhalingen
}
reports-pacer-workload-line = Ongeveer { $reviews } en { $minutes } per dag; { $volatile_cards } zouden zonder extra herhaling onder de 90 % zakken, ongeveer { $consolidation_reviews } aan het einde.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s woorden
reports-cog-scatter-answer-top = { $top } s antwoord
reports-forecast-days-range = Dagen { $from }-{ $to }
reports-forecast-unit-reviews = herhalingen
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = nieuw { $new }, lerend { $learning }, jong { $young }, rijp { $mature }; typisch { $typical }, { $low } tot { $high } { $unit } in een rustige of drukke toekomst
reports-exp-compute-failed = Kon de prestaties niet berekenen: { $error }
reports-drill-busy = Rond eerst de huidige sessie af of stop deze.
reports-compute-failed = Kon de rapporten niet berekenen: { $error }
reports-retention-updated = De gewenste retentie is gewijzigd; de rapporten worden opnieuw berekend.
reports-retention-update-failed = Kon de gewenste retentie niet wijzigen: { $error }
reports-csv-no-folder = Er is geen map gekozen, dus het rapport is niet geschreven.
