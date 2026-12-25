# Draft translation (vi), not yet reviewed by a native speaker. Source: locales/en/ui-misc-2.ftl.
ui-misc-untitled = (không tiêu đề)
ui-misc-grade-choice-line = Câu trả lời của bạn đạt { $pct } % ({ $rule }). Đánh giá gợi ý: { $rating }.
ui-misc-console-script-text-a11y = Văn bản tập lệnh
ui-misc-console-error-end = ở cuối
ui-misc-console-error-line = dòng { $line }
ui-misc-console-error-detail = { $where }: { $message }
ui-misc-console-line-plain = { $time }s  { $text }
ui-misc-console-line-command = { $time }s  › { $text }
ui-misc-console-line-error = { $time }s  lỗi: { $text }
ui-misc-console-line-event = { $time }s  sự kiện { $text }
ui-misc-console-line-script = { $time }s  + { $text }
ui-misc-console-line-stdout = { $time }s  stdout: { $text }
ui-misc-console-line-stderr = { $time }s  stderr: { $text }
ui-misc-prompts-exported = { $n ->
    [one] Đã lưu { $n } câu lệnh gợi ý vào { $folder }.
   *[other] Đã lưu { $n } câu lệnh gợi ý vào { $folder }.
}
ui-misc-prompts-not-text = { $name } không phải tệp văn bản. Với PDF, hãy sao chép nội dung vào một tệp .txt trước.
ui-misc-prompts-file-empty = { $name } trống.
ui-misc-run-progress-base = { $done } xong · { $open } còn lại
ui-misc-run-progress-repeats = { $n ->
    [one] { $base } (1 lần lặp)
   *[other] { $base } ({ $n } lần lặp)
}
ui-misc-clock-one-min = Còn một phút
ui-misc-clock-ten-sec = Còn mười giây
ui-misc-clock-time-used = Thời gian đã dùng { $time }
ui-misc-run-time-line = { $pacing }, đã dùng { $used }
ui-misc-run-time-line-rate = { $pacing }, đã dùng { $used }, { $rate } câu trả lời mỗi phút
ui-misc-contrast-range-error = Chọn từ { $lo } đến { $hi } mục cho bài tập đối chiếu.
ui-misc-contrast-saved = Đã lưu điểm phân biệt trong { $targets }.
ui-misc-focus-break-over = Đã hết giờ nghỉ.
ui-misc-focus-recorded = Đã ghi nhận phiên tập trung { $minutes } phút; hôm nay { $today } phút.
ui-misc-focus-recorded-towards = Đã ghi nhận phiên tập trung { $minutes } phút cho "{ $title }"; hôm nay { $today } phút.
ui-misc-focus-record-failed = Không thể ghi nhận phiên tập trung: { $error }
ui-misc-focus-diary-draft = { $n ->
    [one] Phiên tập trung { $n } phút.
   *[other] Phiên tập trung { $n } phút.
}
ui-misc-tutorial-step-1-title = Tạo một bộ thẻ
ui-misc-tutorial-step-1-text = Bộ thẻ lưu những gì bạn học cho một môn học. Nhấn "+ Create" trên thanh trên cùng, chọn loại là Bộ thẻ, đặt tên và tạo.
ui-misc-tutorial-step-2-title = Tạo một thẻ
ui-misc-tutorial-step-2-text = Nhấn "+ Create" lần nữa, giữ loại là Thẻ, chọn bộ thẻ của bạn làm thư mục mẹ và viết câu hỏi ở mặt trước cùng đáp án ở mặt sau.
ui-misc-tutorial-step-3-title = Ôn tập thẻ
ui-misc-tutorial-step-3-text = Chọn bộ thẻ của bạn, bắt đầu ôn tập, nhấn phím Cách để xem đáp án và đánh giá từ 1 đến 4 mức độ bạn đã nhớ.
ui-misc-tutorial-step-4-title = Lên kế hoạch buổi học
ui-misc-tutorial-step-4-text = Chọn một ngày trong lịch và thêm buổi học cho bộ thẻ của bạn, để StudyFrog nhắc bạn.
ui-misc-run-compare-failed = Không thể so sánh câu trả lời của bạn: { $error }
ui-misc-run-exam-compare-failed = Không thể so sánh một câu trả lời; câu đó tính 0 điểm: { $error }
ui-misc-run-rerate-failed = Không thể thay đổi đánh giá: { $error }
ui-misc-run-format-fit-failed = Không thể đọc so sánh định dạng: { $error }
ui-misc-run-save-step-failed = Không thể lưu tiến trình của bạn: { $error }
ui-misc-run-start-failed = Không thể bắt đầu lượt học: { $error }
ui-misc-run-load-item-failed = Không thể tải một mục: { $error }
ui-misc-run-item-unloaded = (không thể tải mục này: { $error })
ui-misc-search-failed = Tìm kiếm thất bại: { $error }
ui-misc-console-exported = Nhật ký bảng điều khiển đã được ghi vào { $path }.
ui-misc-console-export-failed = Không thể ghi nhật ký bảng điều khiển: { $error }
ui-misc-jobs-load-failed = Không thể đọc các tác vụ: { $error }
ui-misc-jobs-saved = Đã lưu. Thiết lập mới sẽ áp dụng từ lần chạy tiếp theo.
ui-misc-jobs-need-name-script = Tác vụ mới cần có tên và kịch bản.
ui-misc-jobs-duplicate = Đã tồn tại tác vụ tên là { $name }.
ui-misc-jobs-added = Đã thêm. Hãy đặt lịch hoặc sự kiện cho tác vụ rồi lưu.
ui-misc-help-need-vault = Hãy mở một kho trước: các trang trợ giúp của bạn được giữ trong đó.
ui-misc-help-default-page-name = Trang của tôi
ui-misc-help-fallback-title = Trang
ui-misc-help-copy-name = { $title } (bản sao của tôi)
ui-misc-help-saved = Đã lưu "{ $name }".
ui-misc-help-deleted = Đã xóa trang.
ui-misc-help-delete-failed = Không thể xóa trang: { $error }
ui-misc-help-unknown-link = Không có trang trợ giúp nào tên là "{ $target }".
ui-misc-help-load-failed = Không thể đọc các trang trợ giúp của bạn: { $error }
ui-misc-poll-failed = Kiểm tra kho thất bại: { $error }
ui-misc-studio-opened = Đã mở { $path }
ui-misc-studio-open-failed = Mở { $path } thất bại: { $error }
ui-misc-studio-saved = Đã lưu kịch bản tới { $path }
ui-misc-studio-save-failed = Lưu kịch bản thất bại: { $error }
ui-misc-studio-result = Kết quả: { $value }
ui-misc-studio-error = Lỗi kịch bản: { $error }
ui-misc-jobs-reading = Đang đọc các tác vụ…
ui-misc-console-cut = … (đã cắt)
ui-misc-console-script-finished = đã hoàn tất
ui-misc-console-script-timeout = đã quá thời gian chờ
ui-misc-console-script-failed = thất bại (mã thoát { $code })
ui-misc-console-script-line = kịch bản { $job } { $how }
ui-misc-choice-no-item = đã nhận được thông báo lựa chọn nhưng không có mục lựa chọn
ui-misc-choice-already-answered = lựa chọn đã được trả lời rồi
ui-misc-choice-bad-options = các tùy chọn đã chọn không khớp với mục
ui-misc-choice-bad-option-num = tùy chọn { $number } không có trên thẻ
ui-misc-choice-nothing-chosen = đã yêu cầu gửi nhưng chưa chọn gì
ui-misc-nav-need-vault = màn hình { $screen } cần một kho đang mở
ui-misc-console-script-started = đã bắt đầu { $job }; đầu ra sẽ hiển thị khi kết thúc
ui-misc-jobs-access-read = đọc
ui-misc-jobs-access-write = ghi
ui-misc-jobs-access-destructive = phá hủy
ui-misc-canvas-badge-card = THẺ
ui-misc-canvas-badge-note = GHI CHÚ
ui-misc-canvas-badge-text = VĂN BẢN
