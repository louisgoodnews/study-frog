# Draft translation (de), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = Im Plan: { $pct } % der Karten lägen am Prüfungstag bei mindestens 90 % Behaltensrate.
reports-pacer-behind = Im Rückstand: nur { $pct } % der Karten lägen am Prüfungstag bei 90 % Behaltensrate; lerne täglich mehr oder beginne früher.
reports-pacer-exam-line = { $n ->
    [one] { $title }: Prüfung am { $date }, in { $n } Tag.
   *[other] { $title }: Prüfung am { $date }, in { $n } Tagen.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } neue Karte
   *[other] { $n } neue Karten
}
reports-pacer-days = { $n ->
    [one] { $n } Tag
   *[other] { $n } Tage
}
reports-pacer-study-line = Beginne mit { $new_cards } pro Tag für { $study_days } ({ $unseen } noch nicht gesehen) und halte die letzten { $rest_days } zur Festigung frei.
reports-pacer-reviews = { $n ->
    [one] { $n } Wiederholung
   *[other] { $n } Wiederholungen
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } Minute
   *[other] { $formatted } Minuten
}
reports-pacer-cards = { $n ->
    [one] { $n } Karte
   *[other] { $n } Karten
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } Festigungswiederholung
   *[other] { $n } Festigungswiederholungen
}
reports-pacer-workload-line = Etwa { $reviews } und { $minutes } pro Tag; { $volatile_cards } würden ohne weitere Wiederholung unter 90 % fallen, etwa { $consolidation_reviews } am Ende.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s Wörter
reports-cog-scatter-answer-top = { $top } s Antwort
reports-forecast-days-range = Tage { $from }–{ $to }
reports-forecast-unit-reviews = Wiederholungen
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = neu { $new }, Lernen { $learning }, jung { $young }, gefestigt { $mature }; typisch { $typical }, { $low } bis { $high } { $unit } in einer ruhigen oder vollen Zukunft
reports-exp-compute-failed = Leistung konnte nicht berechnet werden: { $error }
reports-drill-busy = Beende oder stoppe zuerst den aktuellen Durchlauf.
reports-compute-failed = Berichte konnten nicht berechnet werden: { $error }
reports-retention-updated = Die gewünschte Behaltensrate wurde geändert; die Berichte werden neu berechnet.
reports-retention-update-failed = Die gewünschte Behaltensrate konnte nicht geändert werden: { $error }
reports-csv-no-folder = Es wurde kein Ordner gewählt, daher wurde der Bericht nicht geschrieben.
