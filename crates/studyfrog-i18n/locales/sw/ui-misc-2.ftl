# Draft translation (sw), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (bila kichwa)
ui-misc-grade-choice-line = Jibu lako limepata { $pct } % ({ $rule }). Ukadiriaji uliopendekezwa: { $rating }.
ui-misc-console-script-text-a11y = Maandishi ya hati
ui-misc-console-error-end = mwishoni
ui-misc-console-error-line = mstari { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  hitilafu: { $text }
ui-misc-console-line-event = { $time }s  tukio { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Dokezo { $n } limehifadhiwa katika { $folder }.
   *[other] Madokezo { $n } yamehifadhiwa katika { $folder }.
}
ui-misc-prompts-not-text = { $name } si faili ya maandishi. Kwa PDF, nakili maandishi yake kwenye faili ya .txt kwanza.
ui-misc-prompts-file-empty = { $name } ni tupu.
ui-misc-run-progress-base = { $done } zimekamilika · { $open } zimebaki
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (marudio 1)
   *[other] { $base } (marudio { $n })
}
ui-misc-clock-one-min = Dakika moja imebaki
ui-misc-clock-ten-sec = Sekunde kumi zimebaki
ui-misc-clock-time-used = Muda uliotumika { $time }
ui-misc-run-time-line = { $pacing }, umetumika { $used }
ui-misc-run-time-line-rate = { $pacing }, umetumika { $used }, majibu { $rate } kwa dakika
ui-misc-contrast-range-error = Chagua vipengee { $lo } hadi { $hi } kwa zoezi la kulinganisha.
ui-misc-contrast-saved = Tofauti imehifadhiwa katika { $targets }.
ui-misc-focus-break-over = Mapumziko yamekwisha.
ui-misc-focus-recorded = Kipindi cha umakini cha dak { $minutes } kimerekodiwa; leo dak { $today }.
ui-misc-focus-recorded-towards = Kipindi cha umakini cha dak { $minutes } kimerekodiwa kwa "{ $title }"; leo dak { $today }.
ui-misc-focus-record-failed = Haikuweza kurekodi kipindi cha umakini: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Kipindi cha umakini cha dakika { $n }.
   *[other] Kipindi cha umakini cha dakika { $n }.
}
ui-misc-tutorial-step-1-title = Unda rundo
ui-misc-tutorial-step-1-text = Rundo huhifadhi unachojifunza kwa somo moja. Bonyeza "+ Create" kwenye upau wa juu, chagua Rundo kama aina, lipe jina na uliunde.
ui-misc-tutorial-step-2-title = Unda kadi
ui-misc-tutorial-step-2-text = Bonyeza "+ Create" tena, baki na Kadi kama aina, chagua rundo lako kama mzazi, na uandike swali upande wa mbele na jibu upande wa nyuma.
ui-misc-tutorial-step-3-title = Ifanyie mazoezi
ui-misc-tutorial-step-3-text = Chagua rundo lako, anza mazoezi, bonyeza Space ili kuona jibu na ukadirie jinsi ulivyolijua kuanzia 1 hadi 4.
ui-misc-tutorial-step-4-title = Panga kipindi
ui-misc-tutorial-step-4-text = Chagua siku kwenye kalenda na uongeze kipindi cha masomo kwa rundo lako, ili StudyFrog ikukumbushe.
ui-misc-run-compare-failed = Haikuweza kulinganisha jibu lako: { $error }
ui-misc-run-exam-compare-failed = Haikuweza kulinganisha jibu; linahesabiwa 0: { $error }
ui-misc-run-rerate-failed = Haikuweza kubadilisha ukadiriaji: { $error }
ui-misc-run-format-fit-failed = Haikuweza kusoma ulinganisho wa umbizo: { $error }
ui-misc-run-save-step-failed = Haikuweza kuhifadhi maendeleo yako: { $error }
ui-misc-run-start-failed = Haikuweza kuanza kipindi: { $error }
ui-misc-run-load-item-failed = Haikuweza kupakia kipengee: { $error }
ui-misc-run-item-unloaded = (kipengee hiki hakikuweza kupakiwa: { $error })
ui-misc-search-failed = Utafutaji umeshindikana: { $error }
ui-misc-console-exported = Kumbukumbu ya koni imeandikwa kwa { $path }.
ui-misc-console-export-failed = Haikuweza kuandika kumbukumbu ya koni: { $error }
ui-misc-jobs-load-failed = Haikuweza kusoma kazi: { $error }
ui-misc-jobs-saved = Imehifadhiwa. Mipangilio mipya itatumika kuanzia uendeshaji unaofuata.
ui-misc-jobs-need-name-script = Kazi mpya inahitaji jina na hati.
ui-misc-jobs-duplicate = Kazi inayoitwa { $name } tayari ipo.
ui-misc-jobs-added = Imeongezwa. Weka ratiba au matukio yake, kisha hifadhi.
ui-misc-help-need-vault = Fungua vault kwanza: kurasa zako za usaidizi zinahifadhiwa ndani yake.
ui-misc-help-default-page-name = Ukurasa wangu
ui-misc-help-fallback-title = Ukurasa
ui-misc-help-copy-name = { $title } (nakala yangu)
ui-misc-help-saved = Imehifadhiwa "{ $name }".
ui-misc-help-deleted = Ukurasa umefutwa.
ui-misc-help-delete-failed = Ukurasa haukuweza kufutwa: { $error }
ui-misc-help-unknown-link = Hakuna ukurasa wa usaidizi unaoitwa "{ $target }".
ui-misc-help-load-failed = Kurasa zako za usaidizi hazikuweza kusomwa: { $error }
ui-misc-poll-failed = Kuangalia vault kumeshindikana: { $error }
ui-misc-studio-opened = Imefunguliwa { $path }
ui-misc-studio-open-failed = Imeshindwa kufungua { $path }: { $error }
ui-misc-studio-saved = Hati imehifadhiwa kwenye { $path }
ui-misc-studio-save-failed = Imeshindwa kuhifadhi hati: { $error }
ui-misc-studio-result = Matokeo: { $value }
ui-misc-studio-error = Hitilafu ya hati: { $error }
ui-misc-jobs-reading = Inasoma kazi…
ui-misc-console-cut = … (imekatwa)
ui-misc-console-script-finished = imekamilika
ui-misc-console-script-timeout = imepitiliza muda wake
ui-misc-console-script-failed = imeshindikana (msimbo wa kutoka { $code })
ui-misc-console-script-line = hati { $job } { $how }
ui-misc-choice-no-item = ujumbe wa chaguo ulifika bila kipengee cha chaguo
ui-misc-choice-already-answered = chaguo tayari limejibiwa
ui-misc-choice-bad-options = chaguo zilizoteuliwa hazilingani na kipengee
ui-misc-choice-bad-option-num = chaguo la { $number } haliko kwenye kadi
ui-misc-choice-nothing-chosen = uwasilishaji umeombwa bila chochote kilichochaguliwa
ui-misc-nav-need-vault = skrini ya { $screen } inahitaji vault iliyofunguliwa
ui-misc-console-script-started = { $job } imeanzishwa; matokeo yake yatafuata itakapomalizika
ui-misc-jobs-access-read = kusoma
ui-misc-jobs-access-write = kuandika
ui-misc-jobs-access-destructive = uharibifu
ui-misc-canvas-badge-card = KADI
ui-misc-canvas-badge-note = DOKEZO
ui-misc-canvas-badge-text = MAANDISHI
