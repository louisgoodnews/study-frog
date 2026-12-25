# Draft translation (et), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = Graafikus: { $pct } % kaartidest oleks eksamipäeval 90 % meenumisel.
reports-pacer-behind = Maas: ainult { $pct } % kaartidest oleks eksamipäeval 90 % meenumisel; õpi iga päev rohkem või alusta varem.
reports-pacer-exam-line = { $n ->
    [one] { $title }: eksam { $date }, { $n } päeva pärast.
   *[other] { $title }: eksam { $date }, { $n } päeva pärast.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } uus kaart
   *[other] { $n } uut kaarti
}
reports-pacer-days = { $n ->
    [one] { $n } päev
   *[other] { $n } päeva
}
reports-pacer-study-line = Alusta { $new_cards } päevas { $study_days } jooksul ({ $unseen } veel nägemata) ning jäta viimased { $rest_days } kinnistamiseks.
reports-pacer-reviews = { $n ->
    [one] { $n } kordamine
   *[other] { $n } kordamist
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minut
   *[other] { $formatted } minutit
}
reports-pacer-cards = { $n ->
    [one] { $n } kaart
   *[other] { $n } kaarti
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } kinnistamiskordamine
   *[other] { $n } kinnistamiskordamist
}
reports-pacer-workload-line = Umbes { $reviews } ja { $minutes } päevas; { $volatile_cards } langeks ilma veel ühe kordamiseta alla 90 %, lõpus umbes { $consolidation_reviews }.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s sõnad
reports-cog-scatter-answer-top = { $top } s vastus
reports-forecast-days-range = Päevad { $from }–{ $to }
reports-forecast-unit-reviews = kordamist
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = uued { $new }, õppimisel { $learning }, noored { $young }, küpsed { $mature }; tavaliselt { $typical }, { $low } kuni { $high } { $unit } rahulikus või tihedas tulevikus
reports-exp-compute-failed = Sooritust ei saanud arvutada: { $error }
reports-drill-busy = Lõpetage või peatage esmalt praegune sessioon.
reports-compute-failed = Aruandeid ei saanud arvutada: { $error }
reports-retention-updated = Soovitud meelespidamist muudeti; aruanded arvutatakse uuesti.
reports-retention-update-failed = Soovitud meelespidamist ei saanud muuta: { $error }
reports-csv-no-folder = Kausta ei valitud, seega aruannet ei kirjutatud.
