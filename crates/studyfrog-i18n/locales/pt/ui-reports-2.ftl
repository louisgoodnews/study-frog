# Draft translation (pt), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = No ritmo certo: { $pct } % dos cartões estariam com 90 % de recordação no dia.
reports-pacer-behind = Atrasado: apenas { $pct } % dos cartões estariam com 90 % de recordação no dia; estuda mais por dia ou começa mais cedo.
reports-pacer-exam-line = { $n ->
    [one] { $title }: exame em { $date }, daqui a { $n } dia.
   *[other] { $title }: exame em { $date }, daqui a { $n } dias.
}
reports-pacer-new-cards = { $n ->
    [one] { $n } novo cartão
   *[other] { $n } novos cartões
}
reports-pacer-days = { $n ->
    [one] { $n } dia
   *[other] { $n } dias
}
reports-pacer-study-line = Começa com { $new_cards } por dia durante { $study_days } ({ $unseen } nunca vistos) e reserva os últimos { $rest_days } para consolidação.
reports-pacer-reviews = { $n ->
    [one] { $n } revisão
   *[other] { $n } revisões
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } minuto
   *[other] { $formatted } minutos
}
reports-pacer-cards = { $n ->
    [one] { $n } cartão
   *[other] { $n } cartões
}
reports-pacer-consolidation-reviews = { $n ->
    [one] { $n } revisão de consolidação
   *[other] { $n } revisões de consolidação
}
reports-pacer-workload-line = Cerca de { $reviews } e { $minutes } por dia; { $volatile_cards } cairiam abaixo de 90 % sem outra revisão, cerca de { $consolidation_reviews } no final.
reports-cog-bin-plus = { $start }+ s
reports-cog-scatter-zero = 0 s
reports-cog-scatter-words-top = { $top } s palavras
reports-cog-scatter-answer-top = { $top } s resposta
reports-forecast-days-range = Dias { $from }-{ $to }
reports-forecast-unit-reviews = revisões
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = novos { $new }, em aprendizagem { $learning }, jovens { $young }, maduros { $mature }; típico { $typical }, { $low } a { $high } { $unit } num futuro calmo ou intenso
reports-exp-compute-failed = Não foi possível calcular o desempenho: { $error }
reports-drill-busy = Termina ou interrompe primeiro a sessão atual.
reports-compute-failed = Não foi possível calcular os relatórios: { $error }
reports-retention-updated = A retenção desejada foi alterada; os relatórios estão a ser recalculados.
reports-retention-update-failed = Não foi possível alterar a retenção desejada: { $error }
reports-csv-no-folder = Nenhuma pasta foi escolhida, portanto o relatório não foi escrito.
