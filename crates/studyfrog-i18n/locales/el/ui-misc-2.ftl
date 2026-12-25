# Draft translation (el), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (χωρίς τίτλο)
ui-misc-grade-choice-line = Η απάντησή σας συγκέντρωσε { $pct } % ({ $rule }). Προτεινόμενη αξιολόγηση: { $rating }.
ui-misc-console-script-text-a11y = Κείμενο σεναρίου
ui-misc-console-error-end = στο τέλος
ui-misc-console-error-line = γραμμή { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  σφάλμα: { $text }
ui-misc-console-line-event = { $time }s  συμβάν { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Αποθηκεύτηκε { $n } προτροπή στον φάκελο { $folder }.
   *[other] Αποθηκεύτηκαν { $n } προτροπές στον φάκελο { $folder }.
}
ui-misc-prompts-not-text = Το { $name } δεν είναι αρχείο κειμένου. Για PDF, αντιγράψτε πρώτα το κείμενό του σε αρχείο .txt.
ui-misc-prompts-file-empty = Το { $name } είναι κενό.
ui-misc-run-progress-base = { $done } ολοκληρώθηκαν · { $open } απομένουν
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 επανάληψη)
   *[other] { $base } ({ $n } επαναλήψεις)
}
ui-misc-clock-one-min = Απομένει ένα λεπτό
ui-misc-clock-ten-sec = Απομένουν δέκα δευτερόλεπτα
ui-misc-clock-time-used = Χρόνος που χρησιμοποιήθηκε { $time }
ui-misc-run-time-line = { $pacing }, χρησιμοποιήθηκαν { $used }
ui-misc-run-time-line-rate = { $pacing }, χρησιμοποιήθηκαν { $used }, { $rate } απαντήσεις το λεπτό
ui-misc-contrast-range-error = Επιλέξτε { $lo } έως { $hi } στοιχεία για μια άσκηση αντιπαραβολής.
ui-misc-contrast-saved = Η διάκριση διατηρήθηκε στο { $targets }.
ui-misc-focus-break-over = Το διάλειμμα έληξε.
ui-misc-focus-recorded = Καταγράφηκε μπλοκ εστίασης { $minutes } λεπτών· { $today } λεπτά σήμερα.
ui-misc-focus-recorded-towards = Καταγράφηκε μπλοκ εστίασης { $minutes } λεπτών για «{ $title }»· { $today } λεπτά σήμερα.
ui-misc-focus-record-failed = Δεν ήταν δυνατή η καταγραφή του μπλοκ εστίασης: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Συνεδρία εστίασης { $n } λεπτού.
   *[other] Συνεδρία εστίασης { $n } λεπτών.
}
ui-misc-tutorial-step-1-title = Δημιουργήστε μια δέσμη
ui-misc-tutorial-step-1-text = Μια δέσμη συγκεντρώνει όσα μαθαίνετε για ένα μάθημα. Πατήστε «+ Δημιουργία» στην επάνω γραμμή, επιλέξτε Δέσμη ως τύπο, δώστε της όνομα και δημιουργήστε τη.
ui-misc-tutorial-step-2-title = Δημιουργήστε μια κάρτα
ui-misc-tutorial-step-2-text = Πατήστε ξανά «+ Δημιουργία», κρατήστε Κάρτα ως τύπο, επιλέξτε τη δέσμη σας ως γονέα και γράψτε μια ερώτηση στην όψη και την απάντηση στην πίσω πλευρά.
ui-misc-tutorial-step-3-title = Εξασκηθείτε
ui-misc-tutorial-step-3-text = Επιλέξτε τη δέσμη σας, ξεκινήστε την εξάσκηση, πατήστε Διάστημα για να δείτε την απάντηση και βαθμολογήστε από 1 έως 4 πόσο καλά τη γνωρίζατε.
ui-misc-tutorial-step-4-title = Προγραμματίστε μια συνεδρία
ui-misc-tutorial-step-4-text = Επιλέξτε μια ημέρα στο ημερολόγιο και προσθέστε μια συνεδρία μελέτης για τη δέσμη σας, ώστε το StudyFrog να σας το θυμίσει.
ui-misc-run-compare-failed = Δεν ήταν δυνατή η σύγκριση της απάντησής σας: { $error }
ui-misc-run-exam-compare-failed = Δεν ήταν δυνατή η σύγκριση μιας απάντησης· μετράει για 0: { $error }
ui-misc-run-rerate-failed = Δεν ήταν δυνατή η αλλαγή της αξιολόγησης: { $error }
ui-misc-run-format-fit-failed = Δεν ήταν δυνατή η ανάγνωση της σύγκρισης μορφών: { $error }
ui-misc-run-save-step-failed = Δεν ήταν δυνατή η αποθήκευση της προόδου σας: { $error }
ui-misc-run-start-failed = Δεν ήταν δυνατή η εκκίνηση της εκτέλεσης: { $error }
ui-misc-run-load-item-failed = Δεν ήταν δυνατή η φόρτωση ενός στοιχείου: { $error }
ui-misc-run-item-unloaded = (αυτό το στοιχείο δεν μπόρεσε να φορτωθεί: { $error })
ui-misc-search-failed = Η αναζήτηση απέτυχε: { $error }
ui-misc-console-exported = Το αρχείο καταγραφής κονσόλας γράφτηκε στο { $path }.
ui-misc-console-export-failed = Δεν ήταν δυνατή η εγγραφή του αρχείου καταγραφής κονσόλας: { $error }
ui-misc-jobs-load-failed = Δεν ήταν δυνατή η ανάγνωση των εργασιών: { $error }
ui-misc-jobs-saved = Αποθηκεύτηκε. Οι νέες ρυθμίσεις ισχύουν από την επόμενη εκτέλεση.
ui-misc-jobs-need-name-script = Μια νέα εργασία χρειάζεται όνομα και σενάριο.
ui-misc-jobs-duplicate = Υπάρχει ήδη μια εργασία με όνομα { $name }.
ui-misc-jobs-added = Προστέθηκε. Ορίστε το πρόγραμμα ή τα συμβάντα της και μετά αποθηκεύστε.
ui-misc-help-need-vault = Ανοίξτε πρώτα ένα θησαυροφυλάκιο: οι δικές σας σελίδες βοήθειας φυλάσσονται σε αυτό.
ui-misc-help-default-page-name = Η σελίδα μου
ui-misc-help-fallback-title = Σελίδα
ui-misc-help-copy-name = { $title } (το αντίγραφό μου)
ui-misc-help-saved = Αποθηκεύτηκε «{ $name }».
ui-misc-help-deleted = Η σελίδα διαγράφηκε.
ui-misc-help-delete-failed = Η σελίδα δεν μπόρεσε να διαγραφεί: { $error }
ui-misc-help-unknown-link = Καμία σελίδα βοήθειας δεν ονομάζεται «{ $target }».
ui-misc-help-load-failed = Οι σελίδες βοήθειάς σας δεν μπόρεσαν να διαβαστούν: { $error }
ui-misc-poll-failed = Ο έλεγχος του θησαυροφυλακίου απέτυχε: { $error }
ui-misc-studio-opened = Άνοιξε το { $path }
ui-misc-studio-open-failed = Αποτυχία ανοίγματος του { $path }: { $error }
ui-misc-studio-saved = Το σενάριο αποθηκεύτηκε στο { $path }
ui-misc-studio-save-failed = Αποτυχία αποθήκευσης σεναρίου: { $error }
ui-misc-studio-result = Αποτέλεσμα: { $value }
ui-misc-studio-error = Σφάλμα σεναρίου: { $error }
ui-misc-jobs-reading = Ανάγνωση εργασιών…
ui-misc-console-cut = … (περικοπή)
ui-misc-console-script-finished = ολοκληρώθηκε
ui-misc-console-script-timeout = ξεπέρασε το χρονικό όριο
ui-misc-console-script-failed = απέτυχε (κωδικός εξόδου { $code })
ui-misc-console-script-line = σενάριο { $job } { $how }
ui-misc-choice-no-item = έφτασε μήνυμα επιλογής χωρίς στοιχείο επιλογής
ui-misc-choice-already-answered = η επιλογή έχει ήδη απαντηθεί
ui-misc-choice-bad-options = οι επιλεγμένες επιλογές δεν ταιριάζουν στο στοιχείο
ui-misc-choice-bad-option-num = η επιλογή { $number } δεν βρίσκεται στην κάρτα
ui-misc-choice-nothing-chosen = ζητήθηκε υποβολή χωρίς να έχει επιλεγεί τίποτα
ui-misc-nav-need-vault = η οθόνη { $screen } χρειάζεται ένα ανοιχτό θησαυροφυλάκιο
ui-misc-console-script-started = ξεκίνησε το { $job }· η έξοδός του θα εμφανιστεί όταν ολοκληρωθεί
ui-misc-jobs-access-read = ανάγνωση
ui-misc-jobs-access-write = εγγραφή
ui-misc-jobs-access-destructive = καταστροφική
ui-misc-canvas-badge-card = ΚΆΡΤΑ
ui-misc-canvas-badge-note = ΣΗΜΕΙΩΣΗ
ui-misc-canvas-badge-text = ΚΕΙΜΕΝΟ
