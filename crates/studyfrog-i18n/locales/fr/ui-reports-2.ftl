# Draft translation (fr), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = Dans les temps : { $pct } % des cartes auraient 90 % de mémorisation le jour J.
reports-pacer-behind = En retard : seulement { $pct } % des cartes auraient 90 % de mémorisation le jour J ; étudiez plus chaque jour ou commencez plus tôt.
reports-pacer-exam-line = { $n ->
    [one] { $title } : examen le { $date }, dans { $n } jour.
   *[other] { $title } : examen le { $date }, dans { $n } jours.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } nouvelle carte
   *[other] { $n } nouvelles cartes
}
reports-pacer-days = { $n ->
    [one] { $n } jour
   *[other] { $n } jours
}
reports-pacer-study-line = Commencez avec { $new_cards } par jour pendant { $study_days } ({ $unseen } jamais vues), puis gardez les { $rest_days } restants pour la consolidation.
reports-pacer-reviews = { $n ->
    [one] { $n } révision
   *[other] { $n } révisions
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minute
   *[other] { $formatted } minutes
}
reports-pacer-cards = { $n ->
    [one] { $n } carte
   *[other] { $n } cartes
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } révision de consolidation
   *[other] { $n } révisions de consolidation
}
reports-pacer-workload-line = Environ { $reviews } et { $minutes } par jour ; { $volatile_cards } passeraient sous 90 % sans autre révision, environ { $consolidation_reviews } à la fin.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s mots
reports-cog-scatter-answer-top = { $top } s réponse
reports-forecast-days-range = Jours { $from }-{ $to }
reports-forecast-unit-reviews = révisions
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = nouvelles { $new }, en apprentissage { $learning }, jeunes { $young }, acquises { $mature } ; typique { $typical }, de { $low } à { $high } { $unit } selon une charge faible ou élevée
reports-exp-compute-failed = Impossible de calculer les performances : { $error }
reports-drill-busy = Terminez ou arrêtez d'abord la session en cours.
reports-compute-failed = Impossible de calculer les rapports : { $error }
reports-retention-updated = La rétention souhaitée a été modifiée ; les rapports sont recalculés.
reports-retention-update-failed = Impossible de modifier la rétention souhaitée : { $error }
reports-csv-no-folder = Aucun dossier n'a été choisi, le rapport n'a donc pas été écrit.
