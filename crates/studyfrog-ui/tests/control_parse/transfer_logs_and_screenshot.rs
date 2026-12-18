use super::*;

#[test]
pub(super) fn transfer_logs_and_screenshot() {
    let e = cmd("export json /tmp/out --stack french --scheduling");
    assert_eq!(
        e,
        Command::Export(ExportArgs {
            format: Format::Json,
            dest: "/tmp/out".into(),
            stack: Some("french".into()),
            scheduling: true
        })
    );
    assert_eq!(
        cmd("logs"),
        Command::Logs(LogsQuery {
            tail: 50,
            follow: false,
            level: None
        })
    );
    assert_eq!(
        cmd("logs --tail 5 --follow --level warn"),
        Command::Logs(LogsQuery {
            tail: 5,
            follow: true,
            level: Some("warn".into())
        })
    );
    assert!(err("logs --level loud").contains("unknown level"));
    assert_eq!(
        cmd("screenshot /tmp/a.png"),
        Command::Screenshot("/tmp/a.png".into())
    );
}

#[test]
pub(super) fn json_requests_carry_their_id_even_when_they_fail() {
    let r = parse_request(r#"{"id": "x1", "cmd": "nav", "args": ["home"]}"#).unwrap();
    assert_eq!((r.id, r.cmd), (json!("x1"), Command::Nav(Screen::Home)));
    let r = parse_request(r#"{"id": 2, "cmd": "item open FLASHCARD_2"}"#).unwrap();
    assert_eq!(r.cmd, Command::Item(ItemCmd::Open("FLASHCARD_2".into())));
    assert_eq!(
        parse_request(r#"{"id": 9, "cmd": "nav", "args": ["x"]}"#)
            .unwrap_err()
            .0,
        json!(9)
    );
    assert!(err(r#"{"id": 9}"#).contains("no \"cmd\""));
    assert!(err("{nope").contains("bad JSON"));
    assert_eq!(parse_request("state").unwrap().id, json!(null));
}

#[test]
pub(super) fn the_default_policy_lets_writes_through_and_refuses_destructive_commands() {
    let p = policy_default();
    assert_eq!(class_of(&cmd("item delete X")), Class::Destructive);
    assert_eq!(class_of(&cmd("item open X")), Class::Read);
    assert_eq!(class_of(&cmd("rehearse rate good")), Class::Write);
    assert!(allowed(&p, &cmd("item create note T")).is_ok());
    assert!(
        allowed(&p, &cmd("item delete X"))
            .unwrap_err()
            .contains("--control-allow-destructive")
    );
    let read_only = ControlPolicy {
        allow_write: false,
        allow_destructive: false,
    };
    assert!(
        allowed(&read_only, &cmd("stack create S"))
            .unwrap_err()
            .contains("read-only")
    );
    assert!(allowed(&read_only, &cmd("query type = card")).is_ok());
    let all = ControlPolicy {
        allow_write: true,
        allow_destructive: true,
    };
    assert!(allowed(&all, &cmd("item delete X")).is_ok());
}
