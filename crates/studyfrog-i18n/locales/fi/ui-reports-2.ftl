# Draft translation (fi), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = Aikataulussa: { $pct } % korteista olisi 90 % muistamistasolla koepäivänä.
reports-pacer-behind = Jäljessä: vain { $pct } % korteista olisi 90 % muistamistasolla koepäivänä; opiskele päivittäin enemmän tai aloita aiemmin.
reports-pacer-exam-line = { $n ->
    [one] { $title }: koe { $date }, { $n } päivän kuluttua.
   *[other] { $title }: koe { $date }, { $n } päivän kuluttua.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } uusi kortti
   *[other] { $n } uutta korttia
}
reports-pacer-days = { $n ->
    [one] { $n } päivä
   *[other] { $n } päivää
}
reports-pacer-study-line = Aloita tahdilla { $new_cards } päivässä { $study_days } ajan ({ $unseen } vielä näkemättä) ja varaa viimeiset { $rest_days } vahvistamiseen.
reports-pacer-reviews = { $n ->
    [one] { $n } kertaus
   *[other] { $n } kertausta
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minuutti
   *[other] { $formatted } minuuttia
}
reports-pacer-cards = { $n ->
    [one] { $n } kortti
   *[other] { $n } korttia
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } vahvistuskertaus
   *[other] { $n } vahvistuskertausta
}
reports-pacer-workload-line = Noin { $reviews } ja { $minutes } päivässä; { $volatile_cards } putoaisi alle 90 % ilman uutta kertausta, lopussa noin { $consolidation_reviews }.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s sanat
reports-cog-scatter-answer-top = { $top } s vastaus
reports-forecast-days-range = Päivät { $from }-{ $to }
reports-forecast-unit-reviews = kertausta
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = uusia { $new }, opittavia { $learning }, nuoria { $young }, kypsiä { $mature }; tyypillisesti { $typical }, { $low }–{ $high } { $unit } rauhallisessa tai kiireisessä tulevaisuudessa
reports-exp-compute-failed = Suoriutumista ei voitu laskea: { $error }
reports-drill-busy = Viimeistele tai pysäytä nykyinen kierros ensin.
reports-compute-failed = Raportteja ei voitu laskea: { $error }
reports-retention-updated = Haluttu muistamistaso vaihdettiin; raportit lasketaan uudelleen.
reports-retention-update-failed = Haluttua muistamistasoa ei voitu vaihtaa: { $error }
reports-csv-no-folder = Kansiota ei valittu, joten raporttia ei kirjoitettu.
