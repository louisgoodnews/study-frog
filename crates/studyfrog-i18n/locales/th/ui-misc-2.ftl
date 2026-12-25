# Draft translation (th), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (ไม่มีชื่อ)
ui-misc-grade-choice-line = คำตอบของคุณได้ { $pct } % ({ $rule }) คะแนนที่แนะนำ: { $rating }
ui-misc-console-script-text-a11y = ข้อความสคริปต์
ui-misc-console-error-end = ที่ท้ายไฟล์
ui-misc-console-error-line = บรรทัด { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }วิ  { $text }
ui-misc-console-line-command = { $time }วิ  › { $text }
ui-misc-console-line-error = { $time }วิ  ข้อผิดพลาด: { $text }
ui-misc-console-line-event = { $time }วิ  เหตุการณ์ { $text }
ui-misc-console-line-script = { $time }วิ  + { $text }
ui-misc-console-line-stdout = { $time }วิ  stdout: { $text }
ui-misc-console-line-stderr = { $time }วิ  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] บันทึก { $n } พรอมต์ไปยัง { $folder } แล้ว
   *[other] บันทึก { $n } พรอมต์ไปยัง { $folder } แล้ว
}
ui-misc-prompts-not-text = { $name } ไม่ใช่ไฟล์ข้อความ สำหรับ PDF ให้คัดลอกข้อความลงในไฟล์ .txt ก่อน
ui-misc-prompts-file-empty = { $name } ว่างเปล่า
ui-misc-run-progress-base = เสร็จ { $done } · เหลือ { $open }
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (ซ้ำ 1 ครั้ง)
   *[other] { $base } (ซ้ำ { $n } ครั้ง)
}
ui-misc-clock-one-min = เหลืออีกหนึ่งนาที
ui-misc-clock-ten-sec = เหลืออีกสิบวินาที
ui-misc-clock-time-used = เวลาที่ใช้ { $time }
ui-misc-run-time-line = { $pacing }, ใช้ไป { $used }
ui-misc-run-time-line-rate = { $pacing }, ใช้ไป { $used }, { $rate } คำตอบต่อนาที
ui-misc-contrast-range-error = เลือก { $lo } ถึง { $hi } รายการสำหรับการฝึกเปรียบเทียบ
ui-misc-contrast-saved = บันทึกความแตกต่างไว้ใน { $targets } แล้ว
ui-misc-focus-break-over = หมดเวลาพักแล้ว
ui-misc-focus-recorded = บันทึกช่วงโฟกัส { $minutes } นาทีแล้ว; วันนี้ { $today } นาที
ui-misc-focus-recorded-towards = บันทึกช่วงโฟกัส { $minutes } นาทีสำหรับ "{ $title }" แล้ว; วันนี้ { $today } นาที
ui-misc-focus-record-failed = ไม่สามารถบันทึกช่วงโฟกัสได้: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] ช่วงโฟกัส { $n } นาที
   *[other] ช่วงโฟกัส { $n } นาที
}
ui-misc-tutorial-step-1-title = สร้างชุดบัตร
ui-misc-tutorial-step-1-text = ชุดบัตรเก็บสิ่งที่คุณเรียนสำหรับหนึ่งวิชา กด "+ Create" ในแถบด้านบน เลือกประเภทเป็นชุดบัตร ตั้งชื่อ แล้วสร้าง
ui-misc-tutorial-step-2-title = สร้างการ์ด
ui-misc-tutorial-step-2-text = กด "+ Create" อีกครั้ง คงประเภทเป็นการ์ด เลือกชุดบัตรของคุณเป็นรายการหลัก แล้วเขียนคำถามด้านหน้าและคำตอบด้านหลัง
ui-misc-tutorial-step-3-title = ฝึกทบทวน
ui-misc-tutorial-step-3-text = เลือกชุดบัตรของคุณ เริ่มการฝึกทบทวน กด Space เพื่อดูคำตอบ แล้วให้คะแนน 1 ถึง 4 ว่าคุณจำได้ดีแค่ไหน
ui-misc-tutorial-step-4-title = วางแผนเซสชัน
ui-misc-tutorial-step-4-text = เลือกวันในปฏิทินและเพิ่มเซสชันการเรียนสำหรับชุดบัตรของคุณ เพื่อให้ StudyFrog ช่วยเตือน
ui-misc-run-compare-failed = ไม่สามารถเปรียบเทียบคำตอบของคุณได้: { $error }
ui-misc-run-exam-compare-failed = ไม่สามารถเปรียบเทียบคำตอบหนึ่งข้อ คิดเป็น 0 คะแนน: { $error }
ui-misc-run-rerate-failed = ไม่สามารถเปลี่ยนคะแนนได้: { $error }
ui-misc-run-format-fit-failed = ไม่สามารถอ่านการเปรียบเทียบรูปแบบได้: { $error }
ui-misc-run-save-step-failed = ไม่สามารถบันทึกความคืบหน้าของคุณได้: { $error }
ui-misc-run-start-failed = ไม่สามารถเริ่มรอบได้: { $error }
ui-misc-run-load-item-failed = ไม่สามารถโหลดรายการหนึ่งได้: { $error }
ui-misc-run-item-unloaded = (ไม่สามารถโหลดรายการนี้ได้: { $error })
ui-misc-search-failed = การค้นหาล้มเหลว: { $error }
ui-misc-console-exported = เขียนบันทึกคอนโซลไปยัง { $path } แล้ว
ui-misc-console-export-failed = ไม่สามารถเขียนบันทึกคอนโซลได้: { $error }
ui-misc-jobs-load-failed = ไม่สามารถอ่านงานได้: { $error }
ui-misc-jobs-saved = บันทึกแล้ว การตั้งค่าใหม่จะมีผลตั้งแต่การทำงานครั้งถัดไป
ui-misc-jobs-need-name-script = งานใหม่ต้องมีชื่อและสคริปต์
ui-misc-jobs-duplicate = มีงานที่ชื่อ { $name } อยู่แล้ว
ui-misc-jobs-added = เพิ่มแล้ว ตั้งค่ากำหนดการหรือเหตุการณ์ แล้วบันทึก
ui-misc-help-need-vault = เปิดคลังก่อน หน้าวิธีใช้ของคุณจะถูกเก็บไว้ในนั้น
ui-misc-help-default-page-name = หน้าของฉัน
ui-misc-help-fallback-title = หน้า
ui-misc-help-copy-name = { $title } (สำเนาของฉัน)
ui-misc-help-saved = บันทึก "{ $name }" แล้ว
ui-misc-help-deleted = ลบหน้าแล้ว
ui-misc-help-delete-failed = ไม่สามารถลบหน้าได้: { $error }
ui-misc-help-unknown-link = ไม่มีหน้าวิธีใช้ที่ชื่อ "{ $target }"
ui-misc-help-load-failed = ไม่สามารถอ่านหน้าวิธีใช้ของคุณได้: { $error }
ui-misc-poll-failed = การตรวจสอบคลังล้มเหลว: { $error }
ui-misc-studio-opened = เปิด { $path } แล้ว
ui-misc-studio-open-failed = ไม่สามารถเปิด { $path } ได้: { $error }
ui-misc-studio-saved = บันทึกสคริปต์ไปยัง { $path } แล้ว
ui-misc-studio-save-failed = ไม่สามารถบันทึกสคริปต์ได้: { $error }
ui-misc-studio-result = ผลลัพธ์: { $value }
ui-misc-studio-error = ข้อผิดพลาดของสคริปต์: { $error }
ui-misc-jobs-reading = กำลังอ่านงาน…
ui-misc-console-cut = … (ถูกตัดทอน)
ui-misc-console-script-finished = เสร็จสิ้น
ui-misc-console-script-timeout = เกินเวลาที่กำหนด
ui-misc-console-script-failed = ล้มเหลว (รหัสออก { $code })
ui-misc-console-script-line = สคริปต์ { $job } { $how }
ui-misc-choice-no-item = ได้รับข้อความตัวเลือกโดยไม่มีรายการตัวเลือก
ui-misc-choice-already-answered = ตัวเลือกนี้ได้รับคำตอบแล้ว
ui-misc-choice-bad-options = ตัวเลือกที่เลือกไม่ตรงกับรายการ
ui-misc-choice-bad-option-num = ตัวเลือกที่ { $number } ไม่อยู่ในการ์ด
ui-misc-choice-nothing-chosen = มีการร้องขอส่งคำตอบโดยไม่ได้เลือกอะไร
ui-misc-nav-need-vault = หน้าจอ { $screen } ต้องการคลังที่เปิดอยู่
ui-misc-console-script-started = เริ่ม { $job } แล้ว; เอาต์พุตจะแสดงเมื่อเสร็จสิ้น
ui-misc-jobs-access-read = อ่าน
ui-misc-jobs-access-write = เขียน
ui-misc-jobs-access-destructive = ทำลาย
ui-misc-canvas-badge-card = การ์ด
ui-misc-canvas-badge-note = บันทึก
ui-misc-canvas-badge-text = ข้อความ
