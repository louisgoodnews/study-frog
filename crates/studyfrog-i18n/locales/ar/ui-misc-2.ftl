# Draft translation (ar), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (بلا عنوان)
ui-misc-grade-choice-line = حصلت إجابتك على { $pct } % ({ $rule }). التقييم المقترح: { $rating }.
ui-misc-console-script-text-a11y = نص البرنامج النصي
ui-misc-console-error-end = في النهاية
ui-misc-console-error-line = السطر { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }ث  { $text }
ui-misc-console-line-command = { $time }ث  › { $text }
ui-misc-console-line-error = { $time }ث  خطأ: { $text }
ui-misc-console-line-event = { $time }ث  حدث { $text }
ui-misc-console-line-script = { $time }ث  + { $text }
ui-misc-console-line-stdout = { $time }ث  stdout: { $text }
ui-misc-console-line-stderr = { $time }ث  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] تم حفظ موجه واحد ({ $n }) إلى { $folder }.
   *[other] تم حفظ { $n } موجهات إلى { $folder }.
}
ui-misc-prompts-not-text = { $name } ليس ملفًا نصيًا. لملفات PDF، انسخ نصها إلى ملف .txt أولًا.
ui-misc-prompts-file-empty = { $name } فارغ.
ui-misc-run-progress-base = أُنجز { $done } · بقي { $open }
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (إعادة واحدة)
   *[other] { $base } ({ $n } إعادات)
}
ui-misc-clock-one-min = بقيت دقيقة واحدة
ui-misc-clock-ten-sec = بقيت عشر ثوانٍ
ui-misc-clock-time-used = الوقت المستغرق { $time }
ui-misc-run-time-line = { $pacing }، المستغرق { $used }
ui-misc-run-time-line-rate = { $pacing }، المستغرق { $used }، { $rate } إجابات في الدقيقة
ui-misc-contrast-range-error = اختر من { $lo } إلى { $hi } عناصر لتمرين المقارنة.
ui-misc-contrast-saved = حُفظ التمييز في { $targets }.
ui-misc-focus-break-over = انتهت الاستراحة.
ui-misc-focus-recorded = تم تسجيل جلسة تركيز لمدة { $minutes } د؛ اليوم { $today } د.
ui-misc-focus-recorded-towards = تم تسجيل جلسة تركيز لمدة { $minutes } د لـ "{ $title }"؛ اليوم { $today } د.
ui-misc-focus-record-failed = تعذّر تسجيل جلسة التركيز: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] جلسة تركيز لمدة دقيقة واحدة ({ $n }).
   *[other] جلسة تركيز لمدة { $n } دقائق.
}
ui-misc-tutorial-step-1-title = أنشئ رزمة
ui-misc-tutorial-step-1-text = تحفظ الرزمة ما تتعلمه لمادة واحدة. اضغط "+ Create" في الشريط العلوي، واختر الرزمة كنوع، وأعطها اسمًا وأنشئها.
ui-misc-tutorial-step-2-title = أنشئ بطاقة
ui-misc-tutorial-step-2-text = اضغط "+ Create" مرة أخرى، وأبقِ على البطاقة كنوع، واختر رزمتك كأصل، واكتب سؤالاً على الوجه الأمامي والإجابة على الوجه الخلفي.
ui-misc-tutorial-step-3-title = تدرّب عليها
ui-misc-tutorial-step-3-text = اختر رزمتك، وابدأ التمرين، واضغط مسافة لرؤية الإجابة وقيّم مدى معرفتك لها من 1 إلى 4.
ui-misc-tutorial-step-4-title = خطّط لجلسة
ui-misc-tutorial-step-4-text = اختر يومًا في التقويم وأضف جلسة دراسة لرزمتك، حتى يذكّرك StudyFrog.
ui-misc-run-compare-failed = تعذرت مقارنة إجابتك: { $error }
ui-misc-run-exam-compare-failed = تعذرت مقارنة إجابة؛ تُحسب 0: { $error }
ui-misc-run-rerate-failed = تعذر تغيير التقييم: { $error }
ui-misc-run-format-fit-failed = تعذرت قراءة مقارنة التنسيق: { $error }
ui-misc-run-save-step-failed = تعذر حفظ تقدمك: { $error }
ui-misc-run-start-failed = تعذر بدء الجلسة: { $error }
ui-misc-run-load-item-failed = تعذر تحميل عنصر: { $error }
ui-misc-run-item-unloaded = (تعذر تحميل هذا العنصر: { $error })
ui-misc-search-failed = فشل البحث: { $error }
ui-misc-console-exported = تمت كتابة سجل وحدة التحكم إلى { $path }.
ui-misc-console-export-failed = تعذرت كتابة سجل وحدة التحكم: { $error }
ui-misc-jobs-load-failed = تعذرت قراءة المهام: { $error }
ui-misc-jobs-saved = تم الحفظ. تسري الإعدادات الجديدة من التشغيل التالي.
ui-misc-jobs-need-name-script = تحتاج المهمة الجديدة إلى اسم ونص برمجي.
ui-misc-jobs-duplicate = توجد بالفعل مهمة باسم { $name }.
ui-misc-jobs-added = تمت الإضافة. اضبط جدولها أو أحداثها، ثم احفظ.
ui-misc-help-need-vault = افتح خزينة أولاً: تُحفظ صفحات المساعدة الخاصة بك فيها.
ui-misc-help-default-page-name = صفحتي
ui-misc-help-fallback-title = صفحة
ui-misc-help-copy-name = { $title } (نسختي)
ui-misc-help-saved = تم حفظ "{ $name }".
ui-misc-help-deleted = تم حذف الصفحة.
ui-misc-help-delete-failed = تعذر حذف الصفحة: { $error }
ui-misc-help-unknown-link = لا توجد صفحة مساعدة باسم "{ $target }".
ui-misc-help-load-failed = تعذرت قراءة صفحات المساعدة الخاصة بك: { $error }
ui-misc-poll-failed = فشل التحقق من الخزينة: { $error }
ui-misc-studio-opened = تم فتح { $path }
ui-misc-studio-open-failed = فشل فتح { $path }: { $error }
ui-misc-studio-saved = تم حفظ السكربت في { $path }
ui-misc-studio-save-failed = فشل حفظ السكربت: { $error }
ui-misc-studio-result = النتيجة: { $value }
ui-misc-studio-error = خطأ في السكربت: { $error }
ui-misc-jobs-reading = جارٍ قراءة المهام…
ui-misc-console-cut = … (مقتطع)
ui-misc-console-script-finished = انتهى
ui-misc-console-script-timeout = تجاوز مهلة الانتظار
ui-misc-console-script-failed = فشل (رمز الخروج { $code })
ui-misc-console-script-line = السكربت { $job } { $how }
ui-misc-choice-no-item = وصلت رسالة اختيار دون عنصر اختيار
ui-misc-choice-already-answered = تمت الإجابة عن الاختيار بالفعل
ui-misc-choice-bad-options = الخيارات المختارة لا تتوافق مع العنصر
ui-misc-choice-bad-option-num = الخيار { $number } غير موجود على البطاقة
ui-misc-choice-nothing-chosen = طُلب الإرسال دون اختيار أي شيء
ui-misc-nav-need-vault = تحتاج شاشة { $screen } إلى خزينة مفتوحة
ui-misc-console-script-started = بدأ { $job }؛ ستظهر مخرجاته عند انتهائه
ui-misc-jobs-access-read = قراءة
ui-misc-jobs-access-write = كتابة
ui-misc-jobs-access-destructive = إتلافية
ui-misc-canvas-badge-card = بطاقة
ui-misc-canvas-badge-note = ملاحظة
ui-misc-canvas-badge-text = نص
