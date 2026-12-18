use super::*;

#[test]
pub(super) fn a_run_gets_its_socket_its_job_and_the_event_in_its_environment() {
    let paths = app_paths(std::path::Path::new("/h"));
    let l = Launch {
        job: "j".into(),
        script: "sub/x.py".into(),
        args: vec!["a".into()],
        access: Access::Write,
        timeout_secs: 7,
        event: Some(json!({"kind": "item_saved"})),
    };
    let run = command_for(
        &paths,
        "python3.12",
        &l,
        std::path::Path::new("/h/run/s.sock"),
    );
    assert_eq!(run.program, "python3.12");
    assert_eq!(run.args, ["/h/scripts/sub/x.py", "a"]);
    assert_eq!(run.cwd, std::path::Path::new("/h/scripts"));
    let env = |k: &str| run.env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    assert_eq!(env("STUDYFROG_SOCKET").as_deref(), Some("/h/run/s.sock"));
    assert_eq!(env("STUDYFROG_ACCESS").as_deref(), Some("write"));
    assert_eq!(
        env("STUDYFROG_EVENT").as_deref(),
        Some("{\"kind\":\"item_saved\"}")
    );
    assert!(env("PYTHONPATH").unwrap().starts_with("/h/scripts/lib"));
    let sh = command_for(
        &paths,
        "python3",
        &Launch {
            script: "t.sh".into(),
            ..l
        },
        std::path::Path::new("/s"),
    );
    assert_eq!((sh.program.as_str(), sh.args.len()), ("/h/scripts/t.sh", 1));
    let p = |a| access_policy(a);
    assert_eq!(
        (
            p(Access::Read).allow_write,
            p(Access::Read).allow_destructive
        ),
        (false, false)
    );
    assert_eq!(
        (
            p(Access::Write).allow_write,
            p(Access::Write).allow_destructive
        ),
        (true, false)
    );
    assert!(p(Access::Destructive).allow_destructive);
}
