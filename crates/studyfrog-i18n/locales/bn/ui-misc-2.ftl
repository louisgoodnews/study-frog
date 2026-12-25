# Draft translation (bn), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (শিরোনামহীন)
ui-misc-grade-choice-line = আপনার উত্তর { $pct } % পেয়েছে ({ $rule })। প্রস্তাবিত মূল্যায়ন: { $rating }।
ui-misc-console-script-text-a11y = স্ক্রিপ্ট পাঠ্য
ui-misc-console-error-end = শেষে
ui-misc-console-error-line = লাইন { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }সে.  { $text }
ui-misc-console-line-command = { $time }সে.  › { $text }
ui-misc-console-line-error = { $time }সে.  ত্রুটি: { $text }
ui-misc-console-line-event = { $time }সে.  ঘটনা { $text }
ui-misc-console-line-script = { $time }সে.  + { $text }
ui-misc-console-line-stdout = { $time }সে.  stdout: { $text }
ui-misc-console-line-stderr = { $time }সে.  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] { $n }টি প্রম্পট { $folder }-এ সংরক্ষিত হয়েছে।
   *[other] { $n }টি প্রম্পট { $folder }-এ সংরক্ষিত হয়েছে।
}
ui-misc-prompts-not-text = { $name } কোনো পাঠ্য ফাইল নয়। PDF হলে প্রথমে এর পাঠ্য একটি .txt ফাইলে কপি করুন।
ui-misc-prompts-file-empty = { $name } খালি।
ui-misc-run-progress-base = { $done } সম্পন্ন · { $open } বাকি
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 বার পুনরাবৃত্তি)
   *[other] { $base } ({ $n } বার পুনরাবৃত্তি)
}
ui-misc-clock-one-min = এক মিনিট বাকি
ui-misc-clock-ten-sec = দশ সেকেন্ড বাকি
ui-misc-clock-time-used = ব্যবহৃত সময় { $time }
ui-misc-run-time-line = { $pacing }, ব্যবহৃত { $used }
ui-misc-run-time-line-rate = { $pacing }, ব্যবহৃত { $used }, প্রতি মিনিটে { $rate }টি উত্তর
ui-misc-contrast-range-error = তুলনামূলক অনুশীলনের জন্য { $lo } থেকে { $hi }টি আইটেম বেছে নিন।
ui-misc-contrast-saved = পার্থক্যটি { $targets }-এ সংরক্ষণ করা হয়েছে।
ui-misc-focus-break-over = বিরতি শেষ হয়েছে।
ui-misc-focus-recorded = { $minutes } মিনিটের ফোকাস ব্লক নথিভুক্ত হয়েছে; আজ { $today } মিনিট।
ui-misc-focus-recorded-towards = "{ $title }"-এর জন্য { $minutes } মিনিটের ফোকাস ব্লক নথিভুক্ত হয়েছে; আজ { $today } মিনিট।
ui-misc-focus-record-failed = ফোকাস ব্লক নথিভুক্ত করা যায়নি: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] { $n } মিনিটের ফোকাস সেশন।
   *[other] { $n } মিনিটের ফোকাস সেশন।
}
ui-misc-tutorial-step-1-title = একটি স্ট্যাক তৈরি করুন
ui-misc-tutorial-step-1-text = একটি স্ট্যাকে আপনি একটি বিষয়ের জন্য যা শেখেন তা রাখা হয়। উপরের বারে "+ Create" চাপুন, ধরন হিসেবে স্ট্যাক নির্বাচন করুন, নাম দিন এবং তৈরি করুন।
ui-misc-tutorial-step-2-title = একটি কার্ড তৈরি করুন
ui-misc-tutorial-step-2-text = আবার "+ Create" চাপুন, ধরন হিসেবে কার্ড রাখুন, প্যারেন্ট হিসেবে আপনার স্ট্যাক নির্বাচন করুন এবং সামনে একটি প্রশ্ন ও পেছনে উত্তর লিখুন।
ui-misc-tutorial-step-3-title = এটি অনুশীলন করুন
ui-misc-tutorial-step-3-text = আপনার স্ট্যাক নির্বাচন করুন, অনুশীলন শুরু করুন, উত্তর দেখতে স্পেস চাপুন এবং ১ থেকে ৪ পর্যন্ত রেট দিন আপনি এটি কতটা ভালো জানতেন।
ui-misc-tutorial-step-4-title = একটি সেশন পরিকল্পনা করুন
ui-misc-tutorial-step-4-text = ক্যালেন্ডারে একটি দিন নির্বাচন করুন এবং আপনার স্ট্যাকের জন্য একটি অধ্যয়ন সেশন যোগ করুন, যাতে StudyFrog আপনাকে মনে করিয়ে দেয়।
ui-misc-run-compare-failed = আপনার উত্তর তুলনা করা যায়নি: { $error }
ui-misc-run-exam-compare-failed = একটি উত্তর তুলনা করা যায়নি; এটি ০ গণনা করা হয়: { $error }
ui-misc-run-rerate-failed = রেটিং পরিবর্তন করা যায়নি: { $error }
ui-misc-run-format-fit-failed = ফরম্যাট তুলনা পড়া যায়নি: { $error }
ui-misc-run-save-step-failed = আপনার অগ্রগতি সংরক্ষণ করা যায়নি: { $error }
ui-misc-run-start-failed = সেশন শুরু করা যায়নি: { $error }
ui-misc-run-load-item-failed = একটি আইটেম লোড করা যায়নি: { $error }
ui-misc-run-item-unloaded = (এই আইটেমটি লোড করা যায়নি: { $error })
ui-misc-search-failed = অনুসন্ধান ব্যর্থ হয়েছে: { $error }
ui-misc-console-exported = কনসোল লগ { $path }-এ লেখা হয়েছে।
ui-misc-console-export-failed = কনসোল লগ লেখা যায়নি: { $error }
ui-misc-jobs-load-failed = কাজগুলো পড়া যায়নি: { $error }
ui-misc-jobs-saved = সংরক্ষিত। নতুন সেটিংস পরবর্তী চালানো থেকে কার্যকর হবে।
ui-misc-jobs-need-name-script = একটি নতুন কাজের জন্য নাম ও স্ক্রিপ্ট প্রয়োজন।
ui-misc-jobs-duplicate = { $name } নামের একটি কাজ ইতিমধ্যেই রয়েছে।
ui-misc-jobs-added = যোগ করা হয়েছে। এর সময়সূচি বা ইভেন্ট নির্ধারণ করুন, তারপর সংরক্ষণ করুন।
ui-misc-help-need-vault = প্রথমে একটি ভল্ট খুলুন: আপনার নিজস্ব সহায়তা পৃষ্ঠাগুলো এতে সংরক্ষিত থাকে।
ui-misc-help-default-page-name = আমার পৃষ্ঠা
ui-misc-help-fallback-title = পৃষ্ঠা
ui-misc-help-copy-name = { $title } (আমার অনুলিপি)
ui-misc-help-saved = "{ $name }" সংরক্ষিত হয়েছে।
ui-misc-help-deleted = পৃষ্ঠাটি মুছে ফেলা হয়েছে।
ui-misc-help-delete-failed = পৃষ্ঠাটি মুছে ফেলা যায়নি: { $error }
ui-misc-help-unknown-link = "{ $target }" নামে কোনো সহায়তা পৃষ্ঠা নেই।
ui-misc-help-load-failed = আপনার সহায়তা পৃষ্ঠাগুলো পড়া যায়নি: { $error }
ui-misc-poll-failed = ভল্ট পরীক্ষা করা ব্যর্থ হয়েছে: { $error }
ui-misc-studio-opened = { $path } খোলা হয়েছে
ui-misc-studio-open-failed = { $path } খোলা ব্যর্থ হয়েছে: { $error }
ui-misc-studio-saved = স্ক্রিপ্ট { $path }-এ সংরক্ষিত হয়েছে
ui-misc-studio-save-failed = স্ক্রিপ্ট সংরক্ষণ ব্যর্থ হয়েছে: { $error }
ui-misc-studio-result = ফলাফল: { $value }
ui-misc-studio-error = স্ক্রিপ্ট ত্রুটি: { $error }
ui-misc-jobs-reading = কাজগুলো পড়া হচ্ছে…
ui-misc-console-cut = … (কাটা)
ui-misc-console-script-finished = সম্পন্ন
ui-misc-console-script-timeout = এর সময়সীমা অতিক্রম করেছে
ui-misc-console-script-failed = ব্যর্থ হয়েছে (প্রস্থান কোড { $code })
ui-misc-console-script-line = স্ক্রিপ্ট { $job } { $how }
ui-misc-choice-no-item = কোনো পছন্দ আইটেম ছাড়াই একটি পছন্দ বার্তা এসেছে
ui-misc-choice-already-answered = পছন্দটির উত্তর ইতিমধ্যেই দেওয়া হয়েছে
ui-misc-choice-bad-options = নির্বাচিত বিকল্পগুলো আইটেমের সাথে মানানসই নয়
ui-misc-choice-bad-option-num = বিকল্প { $number } কার্ডটিতে নেই
ui-misc-choice-nothing-chosen = কোনো কিছু নির্বাচন না করেই জমা দেওয়ার অনুরোধ করা হয়েছে
ui-misc-nav-need-vault = { $screen } পর্দার জন্য একটি খোলা ভল্ট প্রয়োজন
ui-misc-console-script-started = { $job } শুরু হয়েছে; এটি শেষ হলে এর আউটপুট দেখা যাবে
ui-misc-jobs-access-read = পড়া
ui-misc-jobs-access-write = লেখা
ui-misc-jobs-access-destructive = ধ্বংসাত্মক
ui-misc-canvas-badge-card = কার্ড
ui-misc-canvas-badge-note = নোট
ui-misc-canvas-badge-text = টেক্সট
