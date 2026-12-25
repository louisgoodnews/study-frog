# Draft translation (it), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = In linea: il { $pct } % delle carte avrebbe il 90 % di ricordo il giorno dell'esame.
reports-pacer-behind = In ritardo: solo il { $pct } % delle carte avrebbe il 90 % di ricordo il giorno dell'esame; studia di più ogni giorno o inizia prima.
reports-pacer-exam-line = { $n ->
    [one] { $title }: esame il { $date }, tra { $n } giorno.
   *[other] { $title }: esame il { $date }, tra { $n } giorni.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } nuova carta
   *[other] { $n } nuove carte
}
reports-pacer-days = { $n ->
    [one] { $n } giorno
   *[other] { $n } giorni
}
reports-pacer-study-line = Inizia con { $new_cards } al giorno per { $study_days } ({ $unseen } mai viste), poi lascia gli ultimi { $rest_days } per il consolidamento.
reports-pacer-reviews = { $n ->
    [one] { $n } ripasso
   *[other] { $n } ripassi
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minuto
   *[other] { $formatted } minuti
}
reports-pacer-cards = { $n ->
    [one] { $n } carta
   *[other] { $n } carte
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } ripasso di consolidamento
   *[other] { $n } ripassi di consolidamento
}
reports-pacer-workload-line = Circa { $reviews } e { $minutes } al giorno; { $volatile_cards } scenderebbero sotto il 90 % senza un altro ripasso, circa { $consolidation_reviews } alla fine.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s parole
reports-cog-scatter-answer-top = { $top } s risposta
reports-forecast-days-range = Giorni { $from }-{ $to }
reports-forecast-unit-reviews = ripassi
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = nuove { $new }, in apprendimento { $learning }, giovani { $young }, mature { $mature }; tipico { $typical }, da { $low } a { $high } { $unit } in uno scenario scarico o intenso
reports-exp-compute-failed = Impossibile calcolare le prestazioni: { $error }
reports-drill-busy = Termina o ferma prima la sessione corrente.
reports-compute-failed = Impossibile calcolare i report: { $error }
reports-retention-updated = La ritenzione desiderata è stata modificata; i report vengono ricalcolati.
reports-retention-update-failed = Impossibile modificare la ritenzione desiderata: { $error }
reports-csv-no-folder = Non è stata scelta alcuna cartella, quindi il rapporto non è stato scritto.
