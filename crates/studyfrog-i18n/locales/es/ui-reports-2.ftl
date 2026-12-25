# Draft translation (es), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = Al día: el { $pct } % de las tarjetas tendría un 90 % de recuerdo en esa fecha.
reports-pacer-behind = Con retraso: solo el { $pct } % de las tarjetas tendría un 90 % de recuerdo en esa fecha; estudia más cada día o empieza antes.
reports-pacer-exam-line = { $n ->
    [one] { $title }: examen el { $date }, en { $n } día.
   *[other] { $title }: examen el { $date }, en { $n } días.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } tarjeta nueva
   *[other] { $n } tarjetas nuevas
}
reports-pacer-days = { $n ->
    [one] { $n } día
   *[other] { $n } días
}
reports-pacer-study-line = Empieza con { $new_cards } al día durante { $study_days } ({ $unseen } sin ver), y deja los últimos { $rest_days } para consolidar.
reports-pacer-reviews = { $n ->
    [one] { $n } repaso
   *[other] { $n } repasos
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minuto
   *[other] { $formatted } minutos
}
reports-pacer-cards = { $n ->
    [one] { $n } tarjeta
   *[other] { $n } tarjetas
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } repaso de consolidación
   *[other] { $n } repasos de consolidación
}
reports-pacer-workload-line = Unos { $reviews } y { $minutes } al día; { $volatile_cards } caerían por debajo del 90 % sin otro repaso, unos { $consolidation_reviews } al final.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s palabras
reports-cog-scatter-answer-top = { $top } s respuesta
reports-forecast-days-range = Días { $from }-{ $to }
reports-forecast-unit-reviews = repasos
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = nuevas { $new }, en aprendizaje { $learning }, jóvenes { $young }, maduras { $mature }; típico { $typical }, de { $low } a { $high } { $unit } en un futuro tranquilo o intenso
reports-exp-compute-failed = No se pudo calcular el rendimiento: { $error }
reports-drill-busy = Termina o detén primero la sesión actual.
reports-compute-failed = No se pudieron calcular los informes: { $error }
reports-retention-updated = Se cambió la retención deseada; los informes se vuelven a calcular.
reports-retention-update-failed = No se pudo cambiar la retención deseada: { $error }
reports-csv-no-folder = No se eligió ninguna carpeta, así que no se escribió el informe.
