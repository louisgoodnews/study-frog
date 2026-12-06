//! The ctl command line: the socket option and the words of one command become one request line.
use super::*;
use studyfrog_ui::control_client::parse_ctl_args;

#[test]
fn ctl_takes_a_socket_and_the_words_of_one_command() {
    let words = |l: &[&str]| l.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let a = parse_ctl_args(&words(&[
        "--socket",
        "/s",
        "item",
        "edit",
        "X",
        "title",
        "Two words",
    ]))
    .unwrap();
    assert_eq!(a.socket.as_deref(), Some(Path::new("/s")));
    let line: Value = serde_json::from_str(&request_line(&a.words)).unwrap();
    assert_eq!(
        line,
        json!({"id": 1, "cmd": "item", "args": ["edit", "X", "title", "Two words"]})
    );
    let parsed = parse_request(&request_line(&a.words)).unwrap();
    assert!(format!("{:?}", parsed.cmd).contains("Two words"));
    assert!(parse_ctl_args(&[]).unwrap_err().contains("give a command"));
    assert!(parse_ctl_args(&words(&["--socket"])).is_err());
    let missing = exchange(
        &endpoint_of(Path::new("/nonexistent/control.sock")),
        "state",
        &mut Vec::new(),
    );
    assert!(
        missing
            .unwrap_err()
            .to_string()
            .contains("is StudyFrog running?")
    );
}
