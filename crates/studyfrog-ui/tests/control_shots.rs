#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A screenshot that no frame takes is answered with an error once it has waited too long; one that was
//! answered is not answered again.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use studyfrog_ui::control_window::shots::{SHOT_WAIT, Shot, answer, expire};

fn shot(since: Instant) -> (Shot, std::sync::mpsc::Receiver<String>) {
    let (tx, rx) = channel();
    let s = Shot {
        id: serde_json::json!(7),
        reply: tx,
        since,
        done: Arc::new(AtomicBool::new(false)),
    };
    (s, rx)
}

#[test]
fn a_shot_that_waited_too_long_is_answered_with_an_error() {
    let (s, rx) = shot(Instant::now() - SHOT_WAIT - Duration::from_secs(1));
    let mut shots = vec![s];
    expire(&mut shots, None, 0);
    assert!(shots.is_empty());
    let line = rx.try_recv().expect("an error line");
    assert!(line.contains("\"ok\":false") && line.contains("did not draw the picture in time"));
}

#[test]
fn a_fresh_shot_keeps_waiting() {
    let (s, rx) = shot(Instant::now());
    let mut shots = vec![s];
    expire(&mut shots, None, 0);
    assert_eq!(shots.len(), 1);
    assert!(rx.try_recv().is_err());
}

#[test]
fn an_answered_shot_is_not_answered_twice() {
    let (s, rx) = shot(Instant::now() - SHOT_WAIT - Duration::from_secs(1));
    answer(&s.done, &s.reply, "picture".to_owned());
    let mut shots = vec![s];
    expire(&mut shots, None, 0);
    assert!(shots.is_empty());
    assert_eq!(rx.try_recv().unwrap(), "picture");
    assert!(rx.try_recv().is_err());
}
