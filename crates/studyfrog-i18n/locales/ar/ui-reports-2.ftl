# Draft translation (ar), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = على المسار: { $pct } % من البطاقات ستصل إلى 90 % تذكّرًا في يوم الامتحان.
reports-pacer-behind = متأخر: { $pct } % فقط من البطاقات ستصل إلى 90 % تذكّرًا في يوم الامتحان؛ ادرس أكثر يوميًا أو ابدأ أبكر.
reports-pacer-exam-line = { $n ->
    [one] { $title }: الامتحان في { $date }، بعد { $n } يوم.
   *[other] { $title }: الامتحان في { $date }، بعد { $n } أيام.
}
reports-pacer-new-cards = { $n ->
    [one] بطاقة جديدة واحدة ({ $n })
   *[other] { $n } بطاقات جديدة
}
reports-pacer-days = { $n ->
    [one] يوم واحد ({ $n })
   *[other] { $n } أيام
}
reports-pacer-study-line = ابدأ بـ { $new_cards } يوميًا لمدة { $study_days } ({ $unseen } لم تُرَ بعد)، ثم احتفظ بآخر { $rest_days } للترسيخ.
reports-pacer-reviews = { $n ->
    [one] مراجعة واحدة ({ $n })
   *[other] { $n } مراجعات
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } دقيقة
   *[other] { $formatted } دقائق
}
reports-pacer-cards = { $n ->
    [one] بطاقة واحدة ({ $n })
   *[other] { $n } بطاقات
}
reports-pacer-consolidation-reviews = { $n ->
    [one] مراجعة ترسيخ واحدة ({ $n })
   *[other] { $n } مراجعات ترسيخ
}
reports-pacer-workload-line = نحو { $reviews } و{ $minutes } يوميًا؛ { $volatile_cards } ستهبط دون 90 % من دون مراجعة أخرى، نحو { $consolidation_reviews } في النهاية.
reports-cog-bin-plus = { $start }+ ث
reports-cog-scatter-zero = 0 ث
reports-cog-scatter-words-top = { $top } ث كلمات
reports-cog-scatter-answer-top = { $top } ث إجابة
reports-forecast-days-range = الأيام { $from }-{ $to }
reports-forecast-unit-reviews = مراجعات
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = جديدة { $new }، قيد التعلم { $learning }، حديثة { $young }، راسخة { $mature }؛ المعتاد { $typical }، من { $low } إلى { $high } { $unit } في مستقبل هادئ أو مزدحم
reports-exp-compute-failed = تعذر حساب الأداء: { $error }
reports-drill-busy = أنهِ أو أوقف التشغيل الحالي أولاً.
reports-compute-failed = تعذر حساب التقارير: { $error }
reports-retention-updated = تم تغيير الاستبقاء المطلوب؛ تجري إعادة حساب التقارير.
reports-retention-update-failed = تعذر تغيير الاستبقاء المطلوب: { $error }
reports-csv-no-folder = لم يُختر أي مجلد، لذا لم يُكتب التقرير.
