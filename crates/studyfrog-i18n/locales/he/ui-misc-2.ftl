# Draft translation (he), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (ללא כותרת)
ui-misc-grade-choice-line = תשובתך קיבלה { $pct } % ({ $rule }). דירוג מוצע: { $rating }.
ui-misc-console-script-text-a11y = טקסט הסקריפט
ui-misc-console-error-end = בסוף
ui-misc-console-error-line = שורה { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }ש׳  { $text }
ui-misc-console-line-command = { $time }ש׳  › { $text }
ui-misc-console-line-error = { $time }ש׳  שגיאה: { $text }
ui-misc-console-line-event = { $time }ש׳  אירוע { $text }
ui-misc-console-line-script = { $time }ש׳  + { $text }
ui-misc-console-line-stdout = { $time }ש׳  stdout: { $text }
ui-misc-console-line-stderr = { $time }ש׳  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] נשמרה הנחיה { $n } אל { $folder }.
   *[other] נשמרו { $n } הנחיות אל { $folder }.
}
ui-misc-prompts-not-text = { $name } אינו קובץ טקסט. עבור PDF, העתק תחילה את הטקסט שלו לקובץ .txt.
ui-misc-prompts-file-empty = { $name } ריק.
ui-misc-run-progress-base = { $done } הושלמו · { $open } נותרו
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (חזרה 1)
   *[other] { $base } ({ $n } חזרות)
}
ui-misc-clock-one-min = נותרה דקה אחת
ui-misc-clock-ten-sec = נותרו עשר שניות
ui-misc-clock-time-used = זמן שנוצל { $time }
ui-misc-run-time-line = { $pacing }, נוצלו { $used }
ui-misc-run-time-line-rate = { $pacing }, נוצלו { $used }, { $rate } תשובות לדקה
ui-misc-contrast-range-error = בחר { $lo } עד { $hi } פריטים לתרגול השוואה.
ui-misc-contrast-saved = ההבחנה נשמרה בתוך { $targets }.
ui-misc-focus-break-over = ההפסקה הסתיימה.
ui-misc-focus-recorded = מקטע ריכוז של { $minutes } דק׳ תועד; היום { $today } דק׳.
ui-misc-focus-recorded-towards = מקטע ריכוז של { $minutes } דק׳ תועד עבור "{ $title }"; היום { $today } דק׳.
ui-misc-focus-record-failed = לא ניתן לתעד את מקטע הריכוז: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] הפעלת ריכוז של דקה { $n }.
   *[other] הפעלת ריכוז של { $n } דקות.
}
ui-misc-tutorial-step-1-title = צרו חפיסה
ui-misc-tutorial-step-1-text = חפיסה שומרת את מה שאתם לומדים למקצוע אחד. לחצו על "+ Create" בסרגל העליון, בחרו חפיסה כסוג, תנו לה שם וצרו אותה.
ui-misc-tutorial-step-2-title = צרו כרטיסייה
ui-misc-tutorial-step-2-text = לחצו שוב על "+ Create", השאירו כרטיסייה כסוג, בחרו בחפיסה שלכם כהורה, וכתבו שאלה בצד הקדמי ואת התשובה בצד האחורי.
ui-misc-tutorial-step-3-title = תרגלו אותה
ui-misc-tutorial-step-3-text = בחרו בחפיסה שלכם, התחילו את התרגול, לחצו על מקש הרווח כדי לראות את התשובה ודרגו בין 1 ל-4 עד כמה הכרתם אותה.
ui-misc-tutorial-step-4-title = תכננו מפגש
ui-misc-tutorial-step-4-text = בחרו יום בלוח השנה והוסיפו מפגש למידה לחפיסה שלכם, כדי ש-StudyFrog יזכיר לכם.
ui-misc-run-compare-failed = לא ניתן היה להשוות את תשובתכם: { $error }
ui-misc-run-exam-compare-failed = לא ניתן היה להשוות תשובה; היא נספרת כ-0: { $error }
ui-misc-run-rerate-failed = לא ניתן היה לשנות את הדירוג: { $error }
ui-misc-run-format-fit-failed = לא ניתן היה לקרוא את השוואת התבנית: { $error }
ui-misc-run-save-step-failed = לא ניתן היה לשמור את ההתקדמות שלכם: { $error }
ui-misc-run-start-failed = לא ניתן היה להתחיל את ההרצה: { $error }
ui-misc-run-load-item-failed = לא ניתן היה לטעון פריט: { $error }
ui-misc-run-item-unloaded = (לא ניתן היה לטעון פריט זה: { $error })
ui-misc-search-failed = החיפוש נכשל: { $error }
ui-misc-console-exported = יומן המסוף נכתב אל { $path }.
ui-misc-console-export-failed = לא ניתן היה לכתוב את יומן המסוף: { $error }
ui-misc-jobs-load-failed = לא ניתן היה לקרוא את המשימות: { $error }
ui-misc-jobs-saved = נשמר. ההגדרות החדשות יחולו מההרצה הבאה.
ui-misc-jobs-need-name-script = משימה חדשה דורשת שם ותסריט.
ui-misc-jobs-duplicate = משימה בשם { $name } כבר קיימת.
ui-misc-jobs-added = נוסף. הגדירו את לוח הזמנים או האירועים שלה, ולאחר מכן שמרו.
ui-misc-help-need-vault = פתחו כספת תחילה: דפי העזרה שלכם נשמרים בתוכה.
ui-misc-help-default-page-name = הדף שלי
ui-misc-help-fallback-title = דף
ui-misc-help-copy-name = { $title } (העותק שלי)
ui-misc-help-saved = נשמר "{ $name }".
ui-misc-help-deleted = הדף נמחק.
ui-misc-help-delete-failed = לא ניתן היה למחוק את הדף: { $error }
ui-misc-help-unknown-link = אין דף עזרה בשם "{ $target }".
ui-misc-help-load-failed = לא ניתן היה לקרוא את דפי העזרה שלכם: { $error }
ui-misc-poll-failed = בדיקת הכספת נכשלה: { $error }
ui-misc-studio-opened = נפתח { $path }
ui-misc-studio-open-failed = פתיחת { $path } נכשלה: { $error }
ui-misc-studio-saved = התסריט נשמר אל { $path }
ui-misc-studio-save-failed = שמירת התסריט נכשלה: { $error }
ui-misc-studio-result = תוצאה: { $value }
ui-misc-studio-error = שגיאת תסריט: { $error }
ui-misc-jobs-reading = קורא את המשימות…
ui-misc-console-cut = … (נקטע)
ui-misc-console-script-finished = הסתיים
ui-misc-console-script-timeout = חרג ממגבלת הזמן שלו
ui-misc-console-script-failed = נכשל (קוד יציאה { $code })
ui-misc-console-script-line = תסריט { $job } { $how }
ui-misc-choice-no-item = הודעת בחירה הגיעה ללא פריט בחירה
ui-misc-choice-already-answered = הבחירה כבר נענתה
ui-misc-choice-bad-options = האפשרויות שנבחרו אינן מתאימות לפריט
ui-misc-choice-bad-option-num = אפשרות { $number } אינה בכרטיסייה
ui-misc-choice-nothing-chosen = התבקשה הגשה בלי שנבחר דבר
ui-misc-nav-need-vault = המסך { $screen } דורש כספת פתוחה
ui-misc-console-script-started = { $job } הופעל; הפלט שלו יוצג בסיום
ui-misc-jobs-access-read = קריאה
ui-misc-jobs-access-write = כתיבה
ui-misc-jobs-access-destructive = הרסנית
ui-misc-canvas-badge-card = כרטיסייה
ui-misc-canvas-badge-note = הערה
ui-misc-canvas-badge-text = טקסט
