# Draft translation (ms), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (tiada tajuk)
ui-misc-grade-choice-line = Jawapan anda mendapat { $pct } % ({ $rule }). Penilaian dicadangkan: { $rating }.
ui-misc-console-script-text-a11y = Teks skrip
ui-misc-console-error-end = di hujung
ui-misc-console-error-line = baris { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  ralat: { $text }
ui-misc-console-line-event = { $time }s  peristiwa { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Menyimpan { $n } gesaan ke { $folder }.
   *[other] Menyimpan { $n } gesaan ke { $folder }.
}
ui-misc-prompts-not-text = { $name } bukan fail teks. Untuk PDF, salin teksnya ke dalam fail .txt dahulu.
ui-misc-prompts-file-empty = { $name } kosong.
ui-misc-run-progress-base = { $done } selesai · { $open } tinggal
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 ulangan)
   *[other] { $base } ({ $n } ulangan)
}
ui-misc-clock-one-min = Satu minit lagi
ui-misc-clock-ten-sec = Sepuluh saat lagi
ui-misc-clock-time-used = Masa digunakan { $time }
ui-misc-run-time-line = { $pacing }, digunakan { $used }
ui-misc-run-time-line-rate = { $pacing }, digunakan { $used }, { $rate } jawapan seminit
ui-misc-contrast-range-error = Pilih { $lo } hingga { $hi } item untuk latihan perbandingan.
ui-misc-contrast-saved = Perbezaan disimpan dalam { $targets }.
ui-misc-focus-break-over = Rehat sudah tamat.
ui-misc-focus-recorded = Blok fokus { $minutes } min direkodkan; hari ini { $today } min.
ui-misc-focus-recorded-towards = Blok fokus { $minutes } min direkodkan untuk "{ $title }"; hari ini { $today } min.
ui-misc-focus-record-failed = Tidak dapat merekodkan blok fokus: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sesi fokus selama { $n } minit.
   *[other] Sesi fokus selama { $n } minit.
}
ui-misc-tutorial-step-1-title = Cipta tindanan
ui-misc-tutorial-step-1-text = Tindanan menyimpan apa yang anda pelajari untuk satu subjek. Tekan "+ Create" pada bar atas, pilih Tindanan sebagai jenis, beri nama dan ciptakannya.
ui-misc-tutorial-step-2-title = Cipta kad
ui-misc-tutorial-step-2-text = Tekan "+ Create" sekali lagi, kekalkan Kad sebagai jenis, pilih tindanan anda sebagai induk, dan tulis soalan di hadapan serta jawapan di belakang.
ui-misc-tutorial-step-3-title = Ulang kajinya
ui-misc-tutorial-step-3-text = Pilih tindanan anda, mulakan ulang kaji, tekan Space untuk melihat jawapan dan nilai dari 1 hingga 4 sejauh mana anda mengetahuinya.
ui-misc-tutorial-step-4-title = Rancang sesi
ui-misc-tutorial-step-4-text = Pilih satu hari dalam kalendar dan tambah sesi belajar untuk tindanan anda, supaya StudyFrog mengingatkan anda.
ui-misc-run-compare-failed = Tidak dapat membandingkan jawapan anda: { $error }
ui-misc-run-exam-compare-failed = Tidak dapat membandingkan jawapan; ia dikira 0: { $error }
ui-misc-run-rerate-failed = Tidak dapat menukar penilaian: { $error }
ui-misc-run-format-fit-failed = Tidak dapat membaca perbandingan format: { $error }
ui-misc-run-save-step-failed = Tidak dapat menyimpan kemajuan anda: { $error }
ui-misc-run-start-failed = Tidak dapat memulakan larian: { $error }
ui-misc-run-load-item-failed = Tidak dapat memuatkan satu item: { $error }
ui-misc-run-item-unloaded = (item ini tidak dapat dimuatkan: { $error })
ui-misc-search-failed = Carian gagal: { $error }
ui-misc-console-exported = Log konsol ditulis ke { $path }.
ui-misc-console-export-failed = Tidak dapat menulis log konsol: { $error }
ui-misc-jobs-load-failed = Tidak dapat membaca kerja: { $error }
ui-misc-jobs-saved = Disimpan. Tetapan baharu berkuat kuasa mulai larian seterusnya.
ui-misc-jobs-need-name-script = Kerja baharu memerlukan nama dan skrip.
ui-misc-jobs-duplicate = Kerja bernama { $name } sudah wujud.
ui-misc-jobs-added = Ditambah. Tetapkan jadual atau peristiwanya, kemudian simpan.
ui-misc-help-need-vault = Buka vault dahulu: halaman bantuan anda sendiri disimpan di dalamnya.
ui-misc-help-default-page-name = Halaman saya
ui-misc-help-fallback-title = Halaman
ui-misc-help-copy-name = { $title } (salinan saya)
ui-misc-help-saved = Menyimpan "{ $name }".
ui-misc-help-deleted = Halaman dipadamkan.
ui-misc-help-delete-failed = Halaman tidak dapat dipadamkan: { $error }
ui-misc-help-unknown-link = Tiada halaman bantuan bernama "{ $target }".
ui-misc-help-load-failed = Halaman bantuan anda tidak dapat dibaca: { $error }
ui-misc-poll-failed = Pemeriksaan vault gagal: { $error }
ui-misc-studio-opened = Dibuka { $path }
ui-misc-studio-open-failed = Gagal membuka { $path }: { $error }
ui-misc-studio-saved = Skrip disimpan ke { $path }
ui-misc-studio-save-failed = Gagal menyimpan skrip: { $error }
ui-misc-studio-result = Keputusan: { $value }
ui-misc-studio-error = Ralat skrip: { $error }
ui-misc-jobs-reading = Membaca tugas…
ui-misc-console-cut = … (dipotong)
ui-misc-console-script-finished = tamat
ui-misc-console-script-timeout = melepasi had masanya
ui-misc-console-script-failed = gagal (kod keluar { $code })
ui-misc-console-script-line = skrip { $job } { $how }
ui-misc-choice-no-item = mesej pilihan tiba tanpa item pilihan
ui-misc-choice-already-answered = pilihan sudah dijawab
ui-misc-choice-bad-options = pilihan yang dipilih tidak padan dengan item
ui-misc-choice-bad-option-num = pilihan { $number } tiada pada kad
ui-misc-choice-nothing-chosen = penyerahan diminta tanpa apa-apa dipilih
ui-misc-nav-need-vault = skrin { $screen } memerlukan vault yang terbuka
ui-misc-console-script-started = { $job } dimulakan; outputnya menyusul selepas tamat
ui-misc-jobs-access-read = baca
ui-misc-jobs-access-write = tulis
ui-misc-jobs-access-destructive = merosakkan
ui-misc-canvas-badge-card = KAD
ui-misc-canvas-badge-note = NOTA
ui-misc-canvas-badge-text = TEKS
