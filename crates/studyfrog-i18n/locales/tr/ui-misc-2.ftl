# Draft translation (tr), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (adsız)
ui-misc-grade-choice-line = Yanıtınız % { $pct } aldı ({ $rule }). Önerilen değerlendirme: { $rating }.
ui-misc-console-script-text-a11y = Betik metni
ui-misc-console-error-end = sonda
ui-misc-console-error-line = satır { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }sn  { $text }
ui-misc-console-line-command = { $time }sn  › { $text }
ui-misc-console-line-error = { $time }sn  hata: { $text }
ui-misc-console-line-event = { $time }sn  olay { $text }
ui-misc-console-line-script = { $time }sn  + { $text }
ui-misc-console-line-stdout = { $time }sn  stdout: { $text }
ui-misc-console-line-stderr = { $time }sn  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] { $n } istem { $folder } konumuna kaydedildi.
   *[other] { $n } istem { $folder } konumuna kaydedildi.
}
ui-misc-prompts-not-text = { $name } bir metin dosyası değil. PDF için önce metnini bir .txt dosyasına kopyalayın.
ui-misc-prompts-file-empty = { $name } boş.
ui-misc-run-progress-base = { $done } tamamlandı · { $open } kaldı
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 tekrar)
   *[other] { $base } ({ $n } tekrar)
}
ui-misc-clock-one-min = Bir dakika kaldı
ui-misc-clock-ten-sec = On saniye kaldı
ui-misc-clock-time-used = Kullanılan süre { $time }
ui-misc-run-time-line = { $pacing }, kullanılan { $used }
ui-misc-run-time-line-rate = { $pacing }, kullanılan { $used }, dakikada { $rate } yanıt
ui-misc-contrast-range-error = Karşılaştırmalı alıştırma için { $lo } ile { $hi } arasında öğe seçin.
ui-misc-contrast-saved = Ayrım { $targets } içine kaydedildi.
ui-misc-focus-break-over = Mola bitti.
ui-misc-focus-recorded = { $minutes } dk odak bloğu kaydedildi; bugün { $today } dk.
ui-misc-focus-recorded-towards = "{ $title }" için { $minutes } dk odak bloğu kaydedildi; bugün { $today } dk.
ui-misc-focus-record-failed = Odak bloğu kaydedilemedi: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } dakikalık odak oturumu.
   *[other] { $n } dakikalık odak oturumu.
}
ui-misc-tutorial-step-1-title = Bir deste oluşturun
ui-misc-tutorial-step-1-text = Deste, tek bir ders için öğrendiklerinizi tutar. Üst çubukta „+ Create“ düğmesine basın, tür olarak Deste seçin, bir ad verin ve oluşturun.
ui-misc-tutorial-step-2-title = Bir kart oluşturun
ui-misc-tutorial-step-2-text = Tekrar „+ Create“ düğmesine basın, tür olarak Kart'ı koruyun, üst öğe olarak destenizi seçin ve ön yüze bir soru, arka yüze de yanıtı yazın.
ui-misc-tutorial-step-3-title = Tekrar edin
ui-misc-tutorial-step-3-text = Destenizi seçin, tekrarı başlatın, yanıtı görmek için Boşluk tuşuna basın ve ne kadar iyi bildiğinizi 1 ile 4 arasında derecelendirin.
ui-misc-tutorial-step-4-title = Bir oturum planlayın
ui-misc-tutorial-step-4-text = StudyFrog'un size hatırlatması için takvimden bir gün seçin ve desteniz için bir çalışma oturumu ekleyin.
ui-misc-run-compare-failed = Yanıtınız karşılaştırılamadı: { $error }
ui-misc-run-exam-compare-failed = Bir yanıt karşılaştırılamadı; 0 sayılıyor: { $error }
ui-misc-run-rerate-failed = Derecelendirme değiştirilemedi: { $error }
ui-misc-run-format-fit-failed = Biçim karşılaştırması okunamadı: { $error }
ui-misc-run-save-step-failed = İlerlemeniz kaydedilemedi: { $error }
ui-misc-run-start-failed = Oturum başlatılamadı: { $error }
ui-misc-run-load-item-failed = Bir öğe yüklenemedi: { $error }
ui-misc-run-item-unloaded = (bu öğe yüklenemedi: { $error })
ui-misc-search-failed = Arama başarısız oldu: { $error }
ui-misc-console-exported = Konsol günlüğü şuraya yazıldı: { $path }.
ui-misc-console-export-failed = Konsol günlüğü yazılamadı: { $error }
ui-misc-jobs-load-failed = Görevler okunamadı: { $error }
ui-misc-jobs-saved = Kaydedildi. Yeni ayarlar bir sonraki çalıştırmadan itibaren geçerli olur.
ui-misc-jobs-need-name-script = Yeni bir görev için bir ad ve bir betik gerekir.
ui-misc-jobs-duplicate = { $name } adlı bir görev zaten var.
ui-misc-jobs-added = Eklendi. Zamanlamasını veya olaylarını ayarlayın, ardından kaydedin.
ui-misc-help-need-vault = Önce bir kasa açın: kendi yardım sayfalarınız orada saklanır.
ui-misc-help-default-page-name = Sayfam
ui-misc-help-fallback-title = Sayfa
ui-misc-help-copy-name = { $title } (kopyam)
ui-misc-help-saved = „{ $name }“ kaydedildi.
ui-misc-help-deleted = Sayfa silindi.
ui-misc-help-delete-failed = Sayfa silinemedi: { $error }
ui-misc-help-unknown-link = „{ $target }“ adlı bir yardım sayfası yok.
ui-misc-help-load-failed = Yardım sayfalarınız okunamadı: { $error }
ui-misc-poll-failed = Kasa kontrol edilemedi: { $error }
ui-misc-studio-opened = { $path } açıldı
ui-misc-studio-open-failed = { $path } açılamadı: { $error }
ui-misc-studio-saved = Betik { $path } konumuna kaydedildi
ui-misc-studio-save-failed = Betik kaydedilemedi: { $error }
ui-misc-studio-result = Sonuç: { $value }
ui-misc-studio-error = Betik hatası: { $error }
ui-misc-jobs-reading = Görevler okunuyor…
ui-misc-console-cut = … (kısaltıldı)
ui-misc-console-script-finished = tamamlandı
ui-misc-console-script-timeout = zaman aşımını aştı
ui-misc-console-script-failed = başarısız oldu (çıkış kodu { $code })
ui-misc-console-script-line = betik { $job } { $how }
ui-misc-choice-no-item = seçim öğesi olmayan bir seçim iletisi geldi
ui-misc-choice-already-answered = seçim zaten yanıtlandı
ui-misc-choice-bad-options = seçilen seçenekler öğeyle uyuşmuyor
ui-misc-choice-bad-option-num = { $number } numaralı seçenek kartta yok
ui-misc-choice-nothing-chosen = hiçbir şey seçilmeden gönderme istendi
ui-misc-nav-need-vault = { $screen } ekranı açık bir kasa gerektirir
ui-misc-console-script-started = { $job } başlatıldı; çıktısı bittiğinde gösterilecek
ui-misc-jobs-access-read = okuma
ui-misc-jobs-access-write = yazma
ui-misc-jobs-access-destructive = yıkıcı
ui-misc-canvas-badge-card = KART
ui-misc-canvas-badge-note = NOT
ui-misc-canvas-badge-text = METİN
