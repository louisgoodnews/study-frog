# Draft translation (th), not yet reviewed by a native speaker. Source: locales/en/ui-reports-2.ftl.
reports-pacer-on-track = ตามแผน: การ์ด { $pct } % จะมีความจำ 90 % ในวันสอบ
reports-pacer-behind = ช้ากว่าแผน: การ์ดเพียง { $pct } % จะมีความจำ 90 % ในวันสอบ อ่านเพิ่มในแต่ละวันหรือเริ่มให้เร็วขึ้น
reports-pacer-exam-line = { $n ->
    [one] { $title }: สอบวันที่ { $date }, อีก { $n } วัน
   *[other] { $title }: สอบวันที่ { $date }, อีก { $n } วัน
}
reports-pacer-new-cards = { $n ->
    [one] การ์ดใหม่ { $n } ใบ
   *[other] การ์ดใหม่ { $n } ใบ
}
reports-pacer-days = { $n ->
    [one] { $n } วัน
   *[other] { $n } วัน
}
reports-pacer-study-line = เริ่มด้วย { $new_cards } ต่อวันเป็นเวลา { $study_days } ({ $unseen } ยังไม่เคยเห็น) แล้วเก็บ { $rest_days } สุดท้ายไว้ทบทวนย้ำ
reports-pacer-reviews = { $n ->
    [one] ทบทวน { $n } ครั้ง
   *[other] ทบทวน { $n } ครั้ง
}
reports-pacer-minutes = { $n ->
    [one] { $formatted } นาที
   *[other] { $formatted } นาที
}
reports-pacer-cards = { $n ->
    [one] การ์ด { $n } ใบ
   *[other] การ์ด { $n } ใบ
}
reports-pacer-consolidation-reviews = { $n ->
    [one] ทบทวนย้ำ { $n } ครั้ง
   *[other] ทบทวนย้ำ { $n } ครั้ง
}
reports-pacer-workload-line = ประมาณ { $reviews } และ { $minutes } ต่อวัน; { $volatile_cards } จะลดลงต่ำกว่า 90 % หากไม่ทบทวนอีก ประมาณ { $consolidation_reviews } ในช่วงท้าย
reports-cog-bin-plus = { $start }+ วิ
reports-cog-scatter-zero = 0 วิ
reports-cog-scatter-words-top = { $top } วิ คำ
reports-cog-scatter-answer-top = { $top } วิ คำตอบ
reports-forecast-days-range = วันที่ { $from }-{ $to }
reports-forecast-unit-reviews = ครั้ง
reports-forecast-value = { $value } { $unit }
reports-forecast-detail = ใหม่ { $new }, กำลังเรียน { $learning }, ใหม่ในความจำ { $young }, ชำนาญ { $mature }; โดยทั่วไป { $typical }, { $low } ถึง { $high } { $unit } ในอนาคตที่เบาหรือยุ่ง
reports-exp-compute-failed = ไม่สามารถคำนวณผลการเรียนได้: { $error }
reports-drill-busy = จบหรือหยุดรอบปัจจุบันก่อน
reports-compute-failed = ไม่สามารถคำนวณรายงานได้: { $error }
reports-retention-updated = เปลี่ยนอัตราการคงจำที่ต้องการแล้ว กำลังคำนวณรายงานใหม่
reports-retention-update-failed = ไม่สามารถเปลี่ยนอัตราการคงจำที่ต้องการได้: { $error }
reports-csv-no-folder = ไม่ได้เลือกโฟลเดอร์ จึงไม่ได้เขียนรายงาน
