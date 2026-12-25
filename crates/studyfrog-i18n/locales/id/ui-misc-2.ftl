# Draft translation (id), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (tanpa judul)
ui-misc-grade-choice-line = Jawaban Anda memperoleh { $pct } % ({ $rule }). Penilaian yang disarankan: { $rating }.
ui-misc-console-script-text-a11y = Teks skrip
ui-misc-console-error-end = di akhir
ui-misc-console-error-line = baris { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }d  { $text }
ui-misc-console-line-command = { $time }d  › { $text }
ui-misc-console-line-error = { $time }d  galat: { $text }
ui-misc-console-line-event = { $time }d  peristiwa { $text }
ui-misc-console-line-script = { $time }d  + { $text }
ui-misc-console-line-stdout = { $time }d  stdout: { $text }
ui-misc-console-line-stderr = { $time }d  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Menyimpan { $n } perintah ke { $folder }.
   *[other] Menyimpan { $n } perintah ke { $folder }.
}
ui-misc-prompts-not-text = { $name } bukan berkas teks. Untuk PDF, salin teksnya ke berkas .txt terlebih dahulu.
ui-misc-prompts-file-empty = { $name } kosong.
ui-misc-run-progress-base = { $done } selesai · { $open } tersisa
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 pengulangan)
   *[other] { $base } ({ $n } pengulangan)
}
ui-misc-clock-one-min = Tersisa satu menit
ui-misc-clock-ten-sec = Tersisa sepuluh detik
ui-misc-clock-time-used = Waktu terpakai { $time }
ui-misc-run-time-line = { $pacing }, terpakai { $used }
ui-misc-run-time-line-rate = { $pacing }, terpakai { $used }, { $rate } jawaban per menit
ui-misc-contrast-range-error = Pilih { $lo } hingga { $hi } item untuk latihan kontras.
ui-misc-contrast-saved = Menyimpan perbedaan di { $targets }.
ui-misc-focus-break-over = Istirahat selesai.
ui-misc-focus-recorded = Blok fokus { $minutes } mnt dicatat; hari ini { $today } mnt.
ui-misc-focus-recorded-towards = Blok fokus { $minutes } mnt dicatat untuk "{ $title }"; hari ini { $today } mnt.
ui-misc-focus-record-failed = Tidak dapat mencatat blok fokus: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Sesi fokus { $n } menit.
   *[other] Sesi fokus { $n } menit.
}
ui-misc-tutorial-step-1-title = Buat tumpukan
ui-misc-tutorial-step-1-text = Tumpukan menyimpan hal-hal yang Anda pelajari untuk satu mata pelajaran. Tekan "+ Create" di bilah atas, pilih Tumpukan sebagai jenis, beri nama, lalu buat.
ui-misc-tutorial-step-2-title = Buat kartu
ui-misc-tutorial-step-2-text = Tekan "+ Create" lagi, biarkan Kartu sebagai jenis, pilih tumpukan Anda sebagai induk, lalu tulis pertanyaan di sisi depan dan jawaban di sisi belakang.
ui-misc-tutorial-step-3-title = Latih kartu itu
ui-misc-tutorial-step-3-text = Pilih tumpukan Anda, mulai latihan, tekan Spasi untuk melihat jawaban dan beri nilai 1 hingga 4 seberapa baik Anda mengetahuinya.
ui-misc-tutorial-step-4-title = Rencanakan sesi
ui-misc-tutorial-step-4-text = Pilih satu hari di kalender dan tambahkan sesi belajar untuk tumpukan Anda, agar StudyFrog mengingatkan Anda.
ui-misc-run-compare-failed = Tidak dapat membandingkan jawaban Anda: { $error }
ui-misc-run-exam-compare-failed = Tidak dapat membandingkan sebuah jawaban; dihitung 0: { $error }
ui-misc-run-rerate-failed = Tidak dapat mengubah penilaian: { $error }
ui-misc-run-format-fit-failed = Tidak dapat membaca perbandingan format: { $error }
ui-misc-run-save-step-failed = Tidak dapat menyimpan kemajuan Anda: { $error }
ui-misc-run-start-failed = Tidak dapat memulai sesi: { $error }
ui-misc-run-load-item-failed = Tidak dapat memuat item: { $error }
ui-misc-run-item-unloaded = (item ini tidak dapat dimuat: { $error })
ui-misc-search-failed = Pencarian gagal: { $error }
ui-misc-console-exported = Log konsol ditulis ke { $path }.
ui-misc-console-export-failed = Tidak dapat menulis log konsol: { $error }
ui-misc-jobs-load-failed = Tidak dapat membaca pekerjaan: { $error }
ui-misc-jobs-saved = Disimpan. Pengaturan baru berlaku mulai proses berikutnya.
ui-misc-jobs-need-name-script = Pekerjaan baru memerlukan nama dan skrip.
ui-misc-jobs-duplicate = Pekerjaan bernama { $name } sudah ada.
ui-misc-jobs-added = Ditambahkan. Atur jadwal atau peristiwanya, lalu simpan.
ui-misc-help-need-vault = Buka vault terlebih dahulu: halaman bantuan Anda sendiri disimpan di dalamnya.
ui-misc-help-default-page-name = Halaman saya
ui-misc-help-fallback-title = Halaman
ui-misc-help-copy-name = { $title } (salinan saya)
ui-misc-help-saved = Menyimpan "{ $name }".
ui-misc-help-deleted = Halaman dihapus.
ui-misc-help-delete-failed = Halaman tidak dapat dihapus: { $error }
ui-misc-help-unknown-link = Tidak ada halaman bantuan bernama "{ $target }".
ui-misc-help-load-failed = Halaman bantuan Anda tidak dapat dibaca: { $error }
ui-misc-poll-failed = Pemeriksaan vault gagal: { $error }
ui-misc-studio-opened = Dibuka { $path }
ui-misc-studio-open-failed = Gagal membuka { $path }: { $error }
ui-misc-studio-saved = Skrip disimpan ke { $path }
ui-misc-studio-save-failed = Gagal menyimpan skrip: { $error }
ui-misc-studio-result = Hasil: { $value }
ui-misc-studio-error = Kesalahan skrip: { $error }
ui-misc-jobs-reading = Membaca pekerjaan…
ui-misc-console-cut = … (terpotong)
ui-misc-console-script-finished = selesai
ui-misc-console-script-timeout = melewati batas waktunya
ui-misc-console-script-failed = gagal (kode keluar { $code })
ui-misc-console-script-line = skrip { $job } { $how }
ui-misc-choice-no-item = pesan pilihan tiba tanpa item pilihan
ui-misc-choice-already-answered = pilihan sudah dijawab
ui-misc-choice-bad-options = opsi yang dipilih tidak cocok dengan item
ui-misc-choice-bad-option-num = opsi { $number } tidak ada pada kartu
ui-misc-choice-nothing-chosen = kirim diminta tanpa ada yang dipilih
ui-misc-nav-need-vault = layar { $screen } memerlukan vault yang terbuka
ui-misc-console-script-started = { $job } dimulai; keluarannya akan menyusul setelah selesai
ui-misc-jobs-access-read = baca
ui-misc-jobs-access-write = tulis
ui-misc-jobs-access-destructive = destruktif
ui-misc-canvas-badge-card = KARTU
ui-misc-canvas-badge-note = CATATAN
ui-misc-canvas-badge-text = TEKS
