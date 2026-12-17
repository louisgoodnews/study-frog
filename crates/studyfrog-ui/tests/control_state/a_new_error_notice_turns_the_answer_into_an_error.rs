use super::*;

#[test]
pub(super) fn a_new_error_notice_turns_the_answer_into_an_error() {
    let mut s = State::default();
    let before = s.notice.clone();
    s.notice = Some(Notice {
        kind: NoticeKind::Error,
        text: "Could not save".into(),
    });
    let open = Command::Item(ItemCmd::Open("x".into()));
    assert_eq!(
        result_for(&s, &open, &before).unwrap_err(),
        "Could not save"
    );
    assert!(
        result_for(&s, &Command::State, &before).is_ok(),
        "state always answers"
    );
    assert!(
        result_for(&s, &open, &s.notice.clone()).is_ok(),
        "an old notice is not this command's"
    );
}

#[test]
pub(super) fn answers_and_events_are_single_json_lines() {
    let ok: Value = serde_json::from_str(&ok_line(&json!(4), json!({"a": 1}))).unwrap();
    assert_eq!(ok, json!({"id": 4, "ok": true, "result": {"a": 1}}));
    let err: Value = serde_json::from_str(&err_line(&json!(null), "no")).unwrap();
    assert_eq!(err, json!({"id": null, "ok": false, "error": "no"}));
    assert!(!event_line("log", json!({"m": "a\nb"})).contains('\n'));
}
