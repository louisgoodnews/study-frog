# Draft translation (fil), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (walang pamagat)
ui-misc-grade-choice-line = Nakakuha ang iyong sagot ng { $pct } % ({ $rule }). Mungkahing rating: { $rating }.
ui-misc-console-script-text-a11y = Teksto ng script
ui-misc-console-error-end = sa dulo
ui-misc-console-error-line = linya { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  error: { $text }
ui-misc-console-line-event = { $time }s  kaganapan { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Na-save ang { $n } prompt sa { $folder }.
   *[other] Na-save ang { $n } prompt sa { $folder }.
}
ui-misc-prompts-not-text = Ang { $name } ay hindi text file. Para sa PDF, kopyahin muna ang teksto nito sa isang .txt file.
ui-misc-prompts-file-empty = Walang laman ang { $name }.
ui-misc-run-progress-base = { $done } tapos · { $open } natitira
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 ulit)
   *[other] { $base } ({ $n } ulit)
}
ui-misc-clock-one-min = Isang minuto na lang
ui-misc-clock-ten-sec = Sampung segundo na lang
ui-misc-clock-time-used = Oras na nagamit { $time }
ui-misc-run-time-line = { $pacing }, nagamit { $used }
ui-misc-run-time-line-rate = { $pacing }, nagamit { $used }, { $rate } sagot bawat minuto
ui-misc-contrast-range-error = Pumili ng { $lo } hanggang { $hi } item para sa pagsasanay sa paghahambing.
ui-misc-contrast-saved = Naitago ang pagkakaiba sa { $targets }.
ui-misc-focus-break-over = Tapos na ang pahinga.
ui-misc-focus-recorded = Naitala ang focus block na { $minutes } min; { $today } min ngayong araw.
ui-misc-focus-recorded-towards = Naitala ang focus block na { $minutes } min para sa "{ $title }"; { $today } min ngayong araw.
ui-misc-focus-record-failed = Hindi maitala ang focus block: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Focus session na { $n } minuto.
   *[other] Focus session na { $n } minuto.
}
ui-misc-tutorial-step-1-title = Gumawa ng stack
ui-misc-tutorial-step-1-text = Pinaglalagyan ang stack ng pinag-aaralan mo para sa isang asignatura. Pindutin ang "+ Create" sa itaas na bar, piliin ang Stack bilang uri, bigyan ng pangalan at gawin ito.
ui-misc-tutorial-step-2-title = Gumawa ng card
ui-misc-tutorial-step-2-text = Pindutin muli ang "+ Create", panatilihin ang Card bilang uri, piliin ang iyong stack bilang magulang, at isulat ang tanong sa harap at ang sagot sa likod.
ui-misc-tutorial-step-3-title = Sanayin ito
ui-misc-tutorial-step-3-text = Piliin ang iyong stack, simulan ang pagsasanay, pindutin ang Space para makita ang sagot at i-rate mula 1 hanggang 4 kung gaano mo ito kaalam.
ui-misc-tutorial-step-4-title = Magplano ng sesyon
ui-misc-tutorial-step-4-text = Pumili ng araw sa kalendaryo at magdagdag ng sesyon ng pag-aaral para sa iyong stack, upang paalalahanan ka ng StudyFrog.
ui-misc-run-compare-failed = Hindi maihambing ang iyong sagot: { $error }
ui-misc-run-exam-compare-failed = Hindi maihambing ang isang sagot; binibilang itong 0: { $error }
ui-misc-run-rerate-failed = Hindi mabago ang rating: { $error }
ui-misc-run-format-fit-failed = Hindi mabasa ang paghahambing ng format: { $error }
ui-misc-run-save-step-failed = Hindi mai-save ang iyong pag-usad: { $error }
ui-misc-run-start-failed = Hindi masimulan ang pagtakbo: { $error }
ui-misc-run-load-item-failed = Hindi mai-load ang isang item: { $error }
ui-misc-run-item-unloaded = (hindi mai-load ang item na ito: { $error })
ui-misc-search-failed = Nabigo ang paghahanap: { $error }
ui-misc-console-exported = Naisulat ang console log sa { $path }.
ui-misc-console-export-failed = Hindi maisulat ang console log: { $error }
ui-misc-jobs-load-failed = Hindi mabasa ang mga gawain: { $error }
ui-misc-jobs-saved = Nai-save. Magkakabisa ang mga bagong setting mula sa susunod na pagtakbo.
ui-misc-jobs-need-name-script = Kailangan ng bagong gawain ng pangalan at script.
ui-misc-jobs-duplicate = Mayroon nang gawaing tinatawag na { $name }.
ui-misc-jobs-added = Naidagdag. Itakda ang iskedyul o mga kaganapan nito, pagkatapos ay i-save.
ui-misc-help-need-vault = Magbukas muna ng vault: nakalagay doon ang sarili mong mga pahina ng tulong.
ui-misc-help-default-page-name = Aking pahina
ui-misc-help-fallback-title = Pahina
ui-misc-help-copy-name = { $title } (kopya ko)
ui-misc-help-saved = Nai-save ang "{ $name }".
ui-misc-help-deleted = Nabura ang pahina.
ui-misc-help-delete-failed = Hindi mabura ang pahina: { $error }
ui-misc-help-unknown-link = Walang pahina ng tulong na tinatawag na "{ $target }".
ui-misc-help-load-failed = Hindi mabasa ang iyong mga pahina ng tulong: { $error }
ui-misc-poll-failed = Nabigo ang pagsusuri sa vault: { $error }
ui-misc-studio-opened = Binuksan ang { $path }
ui-misc-studio-open-failed = Nabigong buksan ang { $path }: { $error }
ui-misc-studio-saved = Nai-save ang script sa { $path }
ui-misc-studio-save-failed = Nabigong i-save ang script: { $error }
ui-misc-studio-result = Resulta: { $value }
ui-misc-studio-error = Error sa script: { $error }
ui-misc-jobs-reading = Binabasa ang mga gawain…
ui-misc-console-cut = … (pinutol)
ui-misc-console-script-finished = natapos
ui-misc-console-script-timeout = lumampas sa limitasyon ng oras
ui-misc-console-script-failed = nabigo (exit code { $code })
ui-misc-console-script-line = script na { $job } { $how }
ui-misc-choice-no-item = dumating ang isang mensahe ng pagpili na walang item ng pagpili
ui-misc-choice-already-answered = nasagot na ang pagpili
ui-misc-choice-bad-options = hindi akma sa item ang mga napiling opsyon
ui-misc-choice-bad-option-num = wala sa card ang opsyong { $number }
ui-misc-choice-nothing-chosen = hiniling ang pagpasa nang walang napili
ui-misc-nav-need-vault = kailangan ng screen na { $screen } ng nakabukas na vault
ui-misc-console-script-started = sinimulan ang { $job }; lalabas ang output nito kapag natapos
ui-misc-jobs-access-read = basa
ui-misc-jobs-access-write = sulat
ui-misc-jobs-access-destructive = mapanira
ui-misc-canvas-badge-card = CARD
ui-misc-canvas-badge-note = TALA
ui-misc-canvas-badge-text = TEKSTO
