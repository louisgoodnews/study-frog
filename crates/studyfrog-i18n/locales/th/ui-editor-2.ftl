# Draft translation (th), not yet reviewed by a native speaker. Source: locales/en/ui-editor-2.ftl.
ui-editor-macro-table-help = ตาราง: คอลัมน์ตามแถวเนื้อหา
ui-editor-macro-toc-help = สารบัญของบันทึก
ui-editor-macro-code-help = บล็อกโค้ด พร้อมระบุภาษา
ui-editor-macro-quote-help = ข้อความอ้างอิง
ui-editor-macro-image-help = เลือกรูปภาพที่จะเพิ่ม
ui-editor-macro-color-help = ข้อความมีสี
ui-editor-macro-rule-help = เส้นคั่นแนวนอน (---)
ui-editor-macro-header-help = หัวข้อส่วนพร้อมระดับ
ui-editor-macro-h-help = หัวข้อแบบย่อ
ui-editor-macro-arrow-right-help = ลูกศรขวา (->)
ui-editor-macro-arrow-right-short-help = ทางลัดลูกศรขวา
ui-editor-macro-arrow-left-help = ลูกศรซ้าย (<-)
ui-editor-macro-arrow-left-short-help = ทางลัดลูกศรซ้าย
ui-editor-macro-hide-help = ลิ้นชักซ่อนคำตอบ
ui-editor-macro-spoiler-help = ข้อความสปอยล์แบบพับได้
ui-editor-macro-panel-help = บล็อกหมายเหตุหรือคำเตือน
ui-editor-macro-callout-help = บล็อกเน้นข้อความ
ui-editor-macro-link-help = เทมเพลตลิงก์ Markdown
ui-editor-macro-bold-help = ตัวหนา (**text**)
ui-editor-macro-b-help = ทางลัดตัวหนา
ui-editor-macro-italic-help = ตัวเอียง (*text*)
ui-editor-macro-i-help = ทางลัดตัวเอียง
ui-editor-macro-graph-help = เทมเพลตผังงาน Mermaid
ui-editor-link-missing = ไม่มีรายการที่ชื่อ "{ $target }"
ui-editor-link-failed = ไม่สามารถเปิดตามลิงก์ได้: { $error }
ui-editor-open-failed = ไม่สามารถเปิดได้: { $error }
ui-editor-format-fit-failed = ไม่สามารถอ่านความเหมาะสมของรูปแบบได้: { $error }
ui-editor-backlinks-failed = ไม่สามารถค้นหาลิงก์ได้: { $error }
ui-editor-graph-load-failed = ไม่สามารถโหลดกราฟได้: { $error }
ui-editor-learn-need-save-report = บันทึกโหมดก่อนจึงจะอ่านรายงานได้
ui-editor-learn-report-failed = ไม่สามารถอ่านรายงานได้: { $error }
ui-editor-learn-list-failed = ไม่สามารถแสดงรายการโหมดได้: { $error }
ui-editor-learn-open-failed = ไม่สามารถเปิดโหมดได้: { $error }
ui-editor-learn-fix-first = ยังไม่ได้บันทึก: แก้ไขรายการด้านล่างก่อน
ui-editor-learn-need-save-run = บันทึกโหมดก่อนจึงจะทำงานได้
ui-editor-canvas-new-note-label = บันทึกใหม่
ui-editor-canvas-parse-failed = ไม่สามารถอ่าน { $path } ได้ จึงไม่ได้เปลี่ยนแปลง: { $error }
ui-editor-canvas-undo-plain = เปลี่ยนแคนวาสแล้ว
ui-editor-canvas-undo-stack = เปลี่ยนแคนวาสของ { $stack } แล้ว
ui-editor-canvas-save-failed = ไม่สามารถบันทึกแคนวาสของ { $stack } ได้: { $error } ระบบยังเก็บเค้าโครงไว้ การแก้ไขครั้งถัดไปจะลองใหม่
ui-editor-canvas-node-fallback = โหนด { $id }
ui-editor-canvas-preview-type = **ประเภท**: { $kind }
ui-editor-canvas-preview-item-id = **รหัสรายการ**: `{ $item_id }`
ui-editor-canvas-preview-pos = **ตำแหน่ง**: ({ $x }, { $y })
ui-editor-val-empty-title = ชื่อเรื่องต้องไม่ว่างเปล่า
ui-editor-val-field-title = ชื่อเรื่อง
ui-editor-val-field-desc = คำอธิบาย
ui-editor-val-single-line = { $what } ต้องเป็นบรรทัดเดียวโดยไม่มีอักขระควบคุม
ui-editor-val-field-tag = แท็ก
ui-editor-conflict-flush = ไฟล์ถูกเปลี่ยนแปลงภายนอก StudyFrog ใช้โหลดใหม่จากดิสก์หรือเก็บของฉันไว้ก่อน
ui-editor-learn-need-name = ตั้งชื่อให้โหมด
ui-editor-learn-need-start = กราฟไม่มีโหนดเริ่มต้น
ui-editor-learn-report-runs = { $n ->
    [one] { $n } รอบ
   *[other] { $n } รอบ
}
ui-editor-learn-report-items = { $n ->
    [one] { $n } รายการ
   *[other] { $n } รายการ
}
ui-editor-learn-report-counts = { $runs } (เสร็จ { $finished }), ถึง { $items }
