# Draft translation (hu), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (névtelen)
ui-misc-grade-choice-line = A válaszod { $pct } %-ot ért el ({ $rule }). Javasolt értékelés: { $rating }.
ui-misc-console-script-text-a11y = Szkript szövege
ui-misc-console-error-end = a végén
ui-misc-console-error-line = { $line }. sor
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }mp  { $text }
ui-misc-console-line-command = { $time }mp  › { $text }
ui-misc-console-line-error = { $time }mp  hiba: { $text }
ui-misc-console-line-event = { $time }mp  esemény { $text }
ui-misc-console-line-script = { $time }mp  + { $text }
ui-misc-console-line-stdout = { $time }mp  stdout: { $text }
ui-misc-console-line-stderr = { $time }mp  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] { $n } prompt mentve ide: { $folder }.
   *[other] { $n } prompt mentve ide: { $folder }.
}
ui-misc-prompts-not-text = { $name } nem szöveges fájl. PDF esetén először másold a szövegét egy .txt fájlba.
ui-misc-prompts-file-empty = { $name } üres.
ui-misc-run-progress-base = { $done } kész · { $open } hátra
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 ismétlés)
   *[other] { $base } ({ $n } ismétlés)
}
ui-misc-clock-one-min = Egy perc van hátra
ui-misc-clock-ten-sec = Tíz másodperc van hátra
ui-misc-clock-time-used = Eltelt idő { $time }
ui-misc-run-time-line = { $pacing }, eltelt { $used }
ui-misc-run-time-line-rate = { $pacing }, eltelt { $used }, { $rate } válasz percenként
ui-misc-contrast-range-error = Válassz { $lo }–{ $hi } elemet az összehasonlító gyakorlathoz.
ui-misc-contrast-saved = A megkülönböztetés mentve ide: { $targets }.
ui-misc-focus-break-over = A szünet véget ért.
ui-misc-focus-recorded = { $minutes } perces fókuszblokk rögzítve; ma { $today } perc.
ui-misc-focus-recorded-towards = { $minutes } perces fókuszblokk rögzítve ehhez: „{ $title }”; ma { $today } perc.
ui-misc-focus-record-failed = Nem sikerült rögzíteni a fókuszblokkot: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } perces fókuszülés.
   *[other] { $n } perces fókuszülés.
}
ui-misc-tutorial-step-1-title = Hozz létre egy paklit
ui-misc-tutorial-step-1-text = Egy pakli tartalmazza, amit egy tantárgyból tanulsz. Nyomd meg a "+ Létrehozás" gombot a felső sávban, válaszd a Pakli típust, adj neki nevet, és hozd létre.
ui-misc-tutorial-step-2-title = Hozz létre egy kártyát
ui-misc-tutorial-step-2-text = Nyomd meg ismét a "+ Létrehozás" gombot, hagyd a Kártya típust, válaszd ki szülőnek a paklidat, és írj kérdést az előlapra, választ a hátlapra.
ui-misc-tutorial-step-3-title = Gyakorold
ui-misc-tutorial-step-3-text = Válaszd ki a paklidat, indítsd el a gyakorlást, nyomd meg a Szóközt a válasz megtekintéséhez, és értékeld 1-től 4-ig, mennyire tudtad.
ui-misc-tutorial-step-4-title = Tervezz egy munkamenetet
ui-misc-tutorial-step-4-text = Válassz egy napot a naptárban, és adj hozzá egy tanulási munkamenetet a paklidhoz, hogy a StudyFrog emlékeztessen.
ui-misc-run-compare-failed = Nem sikerült összehasonlítani a válaszodat: { $error }
ui-misc-run-exam-compare-failed = Nem sikerült összehasonlítani egy választ; 0-nak számít: { $error }
ui-misc-run-rerate-failed = Nem sikerült módosítani az értékelést: { $error }
ui-misc-run-format-fit-failed = Nem sikerült kiolvasni a formátum-összehasonlítást: { $error }
ui-misc-run-save-step-failed = Nem sikerült menteni a haladásodat: { $error }
ui-misc-run-start-failed = Nem sikerült elindítani a menetet: { $error }
ui-misc-run-load-item-failed = Nem sikerült betölteni egy elemet: { $error }
ui-misc-run-item-unloaded = (ezt az elemet nem sikerült betölteni: { $error })
ui-misc-search-failed = A keresés sikertelen: { $error }
ui-misc-console-exported = A konzolnapló kiírva ide: { $path }.
ui-misc-console-export-failed = Nem sikerült kiírni a konzolnaplót: { $error }
ui-misc-jobs-load-failed = Nem sikerült beolvasni a feladatokat: { $error }
ui-misc-jobs-saved = Mentve. Az új beállítások a következő futtatástól érvényesek.
ui-misc-jobs-need-name-script = Egy új feladathoz név és szkript szükséges.
ui-misc-jobs-duplicate = Már létezik { $name } nevű feladat.
ui-misc-jobs-added = Hozzáadva. Állítsd be az ütemezését vagy eseményeit, majd mentsd.
ui-misc-help-need-vault = Előbb nyiss meg egy tárolót: a saját súgóoldalaid abban tárolódnak.
ui-misc-help-default-page-name = Saját oldal
ui-misc-help-fallback-title = Oldal
ui-misc-help-copy-name = { $title } (saját másolat)
ui-misc-help-saved = Mentve: "{ $name }".
ui-misc-help-deleted = Az oldal törölve lett.
ui-misc-help-delete-failed = Nem sikerült törölni az oldalt: { $error }
ui-misc-help-unknown-link = Nincs "{ $target }" nevű súgóoldal.
ui-misc-help-load-failed = Nem sikerült beolvasni a súgóoldalaidat: { $error }
ui-misc-poll-failed = A tároló ellenőrzése sikertelen: { $error }
ui-misc-studio-opened = Megnyitva: { $path }
ui-misc-studio-open-failed = Nem sikerült megnyitni a(z) { $path } fájlt: { $error }
ui-misc-studio-saved = Parancsfájl mentve ide: { $path }
ui-misc-studio-save-failed = Nem sikerült menteni a parancsfájlt: { $error }
ui-misc-studio-result = Eredmény: { $value }
ui-misc-studio-error = Parancsfájl-hiba: { $error }
ui-misc-jobs-reading = Feladatok olvasása…
ui-misc-console-cut = … (levágva)
ui-misc-console-script-finished = befejeződött
ui-misc-console-script-timeout = túllépte az időkorlátot
ui-misc-console-script-failed = sikertelen (kilépési kód: { $code })
ui-misc-console-script-line = { $job } parancsfájl: { $how }
ui-misc-choice-no-item = választási üzenet érkezett választási elem nélkül
ui-misc-choice-already-answered = a választás már meg van válaszolva
ui-misc-choice-bad-options = a választott opciók nem illenek az elemhez
ui-misc-choice-bad-option-num = a(z) { $number }. opció nincs a kártyán
ui-misc-choice-nothing-chosen = beküldés kérve kiválasztás nélkül
ui-misc-nav-need-vault = a(z) { $screen } képernyőhöz nyitott széf szükséges
ui-misc-console-script-started = { $job } elindult; a kimenete a befejezéskor következik
ui-misc-jobs-access-read = olvasás
ui-misc-jobs-access-write = írás
ui-misc-jobs-access-destructive = romboló
ui-misc-canvas-badge-card = KÁRTYA
ui-misc-canvas-badge-note = JEGYZET
ui-misc-canvas-badge-text = SZÖVEG
