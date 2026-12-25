# Draft translation (fi), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (nimetön)
ui-misc-grade-choice-line = Vastauksesi sai { $pct } % ({ $rule }). Ehdotettu arvio: { $rating }.
ui-misc-console-script-text-a11y = Skriptiteksti
ui-misc-console-error-end = lopussa
ui-misc-console-error-line = rivi { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  virhe: { $text }
ui-misc-console-line-event = { $time }s  tapahtuma { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Tallennettiin { $n } kehote kansioon { $folder }.
   *[other] Tallennettiin { $n } kehotetta kansioon { $folder }.
}
ui-misc-prompts-not-text = { $name } ei ole tekstitiedosto. PDF:stä kopioi teksti ensin .txt-tiedostoon.
ui-misc-prompts-file-empty = { $name } on tyhjä.
ui-misc-run-progress-base = { $done } tehty · { $open } jäljellä
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 toisto)
   *[other] { $base } ({ $n } toistoa)
}
ui-misc-clock-one-min = Yksi minuutti jäljellä
ui-misc-clock-ten-sec = Kymmenen sekuntia jäljellä
ui-misc-clock-time-used = Käytetty aika { $time }
ui-misc-run-time-line = { $pacing }, käytetty { $used }
ui-misc-run-time-line-rate = { $pacing }, käytetty { $used }, { $rate } vastausta minuutissa
ui-misc-contrast-range-error = Valitse { $lo }–{ $hi } kohdetta vertailuharjoitukseen.
ui-misc-contrast-saved = Ero tallennettu kohteeseen { $targets }.
ui-misc-focus-break-over = Tauko on ohi.
ui-misc-focus-recorded = { $minutes } min keskittymisjakso kirjattu; tänään { $today } min.
ui-misc-focus-recorded-towards = { $minutes } min keskittymisjakso kirjattu kohteelle "{ $title }"; tänään { $today } min.
ui-misc-focus-record-failed = Keskittymisjaksoa ei voitu kirjata: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } minuutin keskittymisistunto.
   *[other] { $n } minuutin keskittymisistunto.
}
ui-misc-tutorial-step-1-title = Luo pakka
ui-misc-tutorial-step-1-text = Pakka sisältää yhden oppiaineen opiskeltavat asiat. Paina yläpalkista "+ Luo", valitse tyypiksi Pakka, anna sille nimi ja luo se.
ui-misc-tutorial-step-2-title = Luo kortti
ui-misc-tutorial-step-2-text = Paina uudelleen "+ Luo", pidä tyyppinä Kortti, valitse pakkasi yläkohteeksi ja kirjoita kysymys etupuolelle ja vastaus kääntöpuolelle.
ui-misc-tutorial-step-3-title = Harjoittele sitä
ui-misc-tutorial-step-3-text = Valitse pakkasi, aloita harjoittelu, näe vastaus painamalla Välilyöntiä ja arvioi numeroilla 1–4 kuinka hyvin osasit sen.
ui-misc-tutorial-step-4-title = Suunnittele istunto
ui-misc-tutorial-step-4-text = Valitse päivä kalenterista ja lisää opiskeluistunto pakallesi, niin StudyFrog muistuttaa sinua.
ui-misc-run-compare-failed = Vastaustasi ei voitu verrata: { $error }
ui-misc-run-exam-compare-failed = Vastausta ei voitu verrata; sen pistemäärä on 0: { $error }
ui-misc-run-rerate-failed = Arviota ei voitu muuttaa: { $error }
ui-misc-run-format-fit-failed = Muotovertailua ei voitu lukea: { $error }
ui-misc-run-save-step-failed = Edistymistäsi ei voitu tallentaa: { $error }
ui-misc-run-start-failed = Kierrosta ei voitu käynnistää: { $error }
ui-misc-run-load-item-failed = Kohdetta ei voitu ladata: { $error }
ui-misc-run-item-unloaded = (tätä kohdetta ei voitu ladata: { $error })
ui-misc-search-failed = Haku epäonnistui: { $error }
ui-misc-console-exported = Konsoliloki kirjoitettiin polkuun { $path }.
ui-misc-console-export-failed = Konsolilokia ei voitu kirjoittaa: { $error }
ui-misc-jobs-load-failed = Töitä ei voitu lukea: { $error }
ui-misc-jobs-saved = Tallennettu. Uudet asetukset astuvat voimaan seuraavalla suorituksella.
ui-misc-jobs-need-name-script = Uusi työ tarvitsee nimen ja skriptin.
ui-misc-jobs-duplicate = Työ nimeltä { $name } on jo olemassa.
ui-misc-jobs-added = Lisätty. Aseta sen aikataulu tai tapahtumat ja tallenna sitten.
ui-misc-help-need-vault = Avaa ensin holvi: omat ohjesivusi säilytetään siinä.
ui-misc-help-default-page-name = Oma sivu
ui-misc-help-fallback-title = Sivu
ui-misc-help-copy-name = { $title } (oma kopio)
ui-misc-help-saved = Tallennettiin "{ $name }".
ui-misc-help-deleted = Sivu poistettiin.
ui-misc-help-delete-failed = Sivua ei voitu poistaa: { $error }
ui-misc-help-unknown-link = Ohjesivua nimeltä "{ $target }" ei ole.
ui-misc-help-load-failed = Ohjesivujasi ei voitu lukea: { $error }
ui-misc-poll-failed = Holvin tarkistus epäonnistui: { $error }
ui-misc-studio-opened = Avattiin { $path }
ui-misc-studio-open-failed = Kohteen { $path } avaaminen epäonnistui: { $error }
ui-misc-studio-saved = Komentosarja tallennettu kohteeseen { $path }
ui-misc-studio-save-failed = Komentosarjan tallentaminen epäonnistui: { $error }
ui-misc-studio-result = Tulos: { $value }
ui-misc-studio-error = Komentosarjavirhe: { $error }
ui-misc-jobs-reading = Luetaan töitä…
ui-misc-console-cut = … (katkaistu)
ui-misc-console-script-finished = valmistui
ui-misc-console-script-timeout = ylitti aikakatkaisun
ui-misc-console-script-failed = epäonnistui (paluukoodi { $code })
ui-misc-console-script-line = komentosarja { $job } { $how }
ui-misc-choice-no-item = valintaviesti saapui ilman valintakohdetta
ui-misc-choice-already-answered = valintaan on jo vastattu
ui-misc-choice-bad-options = valitut vaihtoehdot eivät sovi kohteeseen
ui-misc-choice-bad-option-num = vaihtoehto { $number } ei ole kortissa
ui-misc-choice-nothing-chosen = lähetystä pyydettiin, vaikka mitään ei ole valittu
ui-misc-nav-need-vault = näkymä { $screen } vaatii avoimen holvin
ui-misc-console-script-started = käynnistettiin { $job }; sen tuloste näytetään sen päätyttyä
ui-misc-jobs-access-read = luku
ui-misc-jobs-access-write = kirjoitus
ui-misc-jobs-access-destructive = tuhoava
ui-misc-canvas-badge-card = KORTTI
ui-misc-canvas-badge-note = MUISTIINPANO
ui-misc-canvas-badge-text = TEKSTI
