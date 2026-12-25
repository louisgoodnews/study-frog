# Draft translation (ca), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = Al dia: el { $pct } % de les targetes estaria al 90 % de record el dia de l'examen.
reports-pacer-behind = Endarrerit: només el { $pct } % de les targetes estaria al 90 % de record el dia de l'examen; estudia més cada dia o comença abans.
reports-pacer-exam-line = { $n ->
    [one] { $title }: examen el { $date }, d'aquí a { $n } dia.
   *[other] { $title }: examen el { $date }, d'aquí a { $n } dies.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } targeta nova
   *[other] { $n } targetes noves
}
reports-pacer-days = { $n ->
    [one] { $n } dia
   *[other] { $n } dies
}
reports-pacer-study-line = Comença amb { $new_cards } al dia durant { $study_days } ({ $unseen } mai vistes) i reserva els últims { $rest_days } per consolidar.
reports-pacer-reviews = { $n ->
    [one] { $n } repàs
   *[other] { $n } repassos
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minut
   *[other] { $formatted } minuts
}
reports-pacer-cards = { $n ->
    [one] { $n } targeta
   *[other] { $n } targetes
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } repàs de consolidació
   *[other] { $n } repassos de consolidació
}
reports-pacer-workload-line = Uns { $reviews } i { $minutes } al dia; { $volatile_cards } caurien per sota del 90 % sense un altre repàs, uns { $consolidation_reviews } al final.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s paraules
reports-cog-scatter-answer-top = { $top } s resposta
reports-forecast-days-range = Dies { $from }-{ $to }
reports-forecast-unit-reviews = repassos
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = noves { $new }, aprenent { $learning }, joves { $young }, madures { $mature }; típic { $typical }, de { $low } a { $high } { $unit } en un futur tranquil o intens
reports-exp-compute-failed = No s'ha pogut calcular el rendiment: { $error }
reports-drill-busy = Acaba o atura primer la sessió actual.
reports-compute-failed = No s'han pogut calcular els informes: { $error }
reports-retention-updated = S'ha canviat la retenció desitjada; els informes es tornen a calcular.
reports-retention-update-failed = No s'ha pogut canviar la retenció desitjada: { $error }
reports-csv-no-folder = No s'ha triat cap carpeta, així que l'informe no s'ha escrit.
