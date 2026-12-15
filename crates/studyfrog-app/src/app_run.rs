//! `studyfrog app run [--vault PATH] ...`: the headless run loop of DEC-0068. It is the control daemon,
//! `studyfrog --control-stdio --daemon`, under the name the `app` group uses. The name is handled here, in
//! the binary, so this crate does not depend on `studyfrog-cli`.

/// The daemon's arguments for `app run ...`, or `None` when `args` (the program name first) is not `app run`.
pub fn daemon_args(args: &[String]) -> Option<Vec<String>> {
    let is_app_run = args.get(1).map(String::as_str) == Some("app")
        && args.get(2).map(String::as_str) == Some("run");
    is_app_run.then(|| {
        let mut out = vec![
            args[0].clone(),
            "--control-stdio".to_owned(),
            "--daemon".to_owned(),
        ];
        out.extend(args[3..].iter().cloned());
        out
    })
}
