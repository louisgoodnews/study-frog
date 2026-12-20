use std::time::Duration;

use super::*;

#[test]
fn a_missing_file_comes_back_as_a_miss_with_its_address() {
    let worker = start();
    let job = Job {
        uri: "vault://missing".to_owned(),
        file: PathBuf::from("/nonexistent/studyfrog-picture-test.png"),
        ctx: egui::Context::default(),
    };
    assert!(submit(&worker, job));
    let done = worker
        .done
        .recv_timeout(Duration::from_secs(10))
        .expect("the worker answers");
    assert_eq!(done.uri, "vault://missing");
    assert!(done.image.is_none());
}

#[test]
fn collect_returns_nothing_while_no_decode_has_finished() {
    let worker = start();
    assert!(collect(&worker).is_empty());
}
