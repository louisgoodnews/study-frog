# Draft translation (ar), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = جدول: أعمدة وصفوف محتوى
ui-editor-macro-toc-help = جدول محتويات الملاحظة
ui-editor-macro-code-help = كتلة شيفرة برمجية مع لغة
ui-editor-macro-quote-help = اقتباس
ui-editor-macro-image-help = اختر صورة لإضافتها
ui-editor-macro-color-help = نص ملون
ui-editor-macro-rule-help = خط فاصل أفقي (---)
ui-editor-macro-header-help = عنوان قسم مع مستوى
ui-editor-macro-h-help = عنوان مختصر
ui-editor-macro-arrow-right-help = سهم لليمين (->)
ui-editor-macro-arrow-right-short-help = اختصار سهم لليمين
ui-editor-macro-arrow-left-help = سهم لليسار (<-)
ui-editor-macro-arrow-left-short-help = اختصار سهم لليسار
ui-editor-macro-hide-help = درج إجابة مخفية
ui-editor-macro-spoiler-help = محتوى مخفي قابل للطي
ui-editor-macro-panel-help = كتلة تنبيه أو تحذير
ui-editor-macro-callout-help = كتلة تنبيه
ui-editor-macro-link-help = قالب رابط Markdown
ui-editor-macro-bold-help = نص عريض (**text**)
ui-editor-macro-b-help = اختصار نص عريض
ui-editor-macro-italic-help = نص مائل (*text*)
ui-editor-macro-i-help = اختصار نص مائل
ui-editor-macro-graph-help = قالب مخطط انسيابي Mermaid
ui-editor-link-missing = لا يوجد عنصر بعنوان "{ $target }".
ui-editor-link-failed = تعذر اتباع الرابط: { $error }
ui-editor-open-failed = تعذر فتحه: { $error }
ui-editor-format-fit-failed = تعذرت قراءة ملاءمة التنسيق: { $error }
ui-editor-backlinks-failed = تعذر العثور على الروابط: { $error }
ui-editor-graph-load-failed = تعذر تحميل الرسم البياني: { $error }
ui-editor-learn-need-save-report = احفظ الوضع قبل قراءة تقريره.
ui-editor-learn-report-failed = تعذرت قراءة التقرير: { $error }
ui-editor-learn-list-failed = تعذر سرد الأوضاع: { $error }
ui-editor-learn-open-failed = تعذر فتح الوضع: { $error }
ui-editor-learn-fix-first = لم يُحفظ: أصلح النقاط المذكورة أدناه أولاً.
ui-editor-learn-need-save-run = احفظ الوضع قبل تشغيله.
ui-editor-canvas-new-note-label = ملاحظة جديدة
ui-editor-canvas-parse-failed = تعذرت قراءة { $path }، لذا لم يتم تغييره: { $error }
ui-editor-canvas-undo-plain = تم تغيير اللوحة
ui-editor-canvas-undo-stack = تم تغيير لوحة { $stack }
ui-editor-canvas-save-failed = تعذر حفظ لوحة { $stack }: { $error }. تم الاحتفاظ بالتخطيط؛ سيحاول التحرير التالي مرة أخرى.
ui-editor-canvas-node-fallback = عقدة { $id }
ui-editor-canvas-preview-type = **النوع**: { $kind }
ui-editor-canvas-preview-item-id = **معرّف العنصر**: `{ $item_id }`
ui-editor-canvas-preview-pos = **الموضع**: ({ $x }، { $y })
ui-editor-val-empty-title = يجب ألا يكون العنوان فارغًا
ui-editor-val-field-title = العنوان
ui-editor-val-field-desc = الوصف
ui-editor-val-single-line = يجب أن يكون { $what } سطرًا واحدًا دون محارف تحكم
ui-editor-val-field-tag = وسم
ui-editor-conflict-flush = تغيّر الملف خارج StudyFrog. استخدم إعادة التحميل من القرص أو الاحتفاظ بنسختي أولاً.
ui-editor-learn-need-name = أعطِ الوضع اسمًا
ui-editor-learn-need-start = الرسم البياني ليس له عقدة بداية
ui-editor-learn-report-runs = { $n ->
    [one] جولة واحدة ({ $n })
   *[other] { $n } جولات
}
ui-editor-learn-report-items = { $n ->
    [one] عنصر واحد ({ $n })
   *[other] { $n } عناصر
}
ui-editor-learn-report-counts = { $runs } ({ $finished } مكتملة)، تم الوصول إلى { $items }.
