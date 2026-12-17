use super::*;

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn vault(label: &str) -> Dir {
    let dir = std::env::temp_dir().join(format!("studyfrog-plan-{label}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    Dir(dir)
}

pub(super) fn ids(n: u8) -> IdSource {
    IdSource {
        now_ms: 1_800_000_000_000 + u64::from(n),
        random: [n; 10],
    }
}

#[test]
pub(super) fn a_local_day_is_found_from_the_offset_at_each_instant() {
    let ms = |s: &str| studyfrog_md::rfc3339::parse_rfc3339(s).unwrap();
    let utc = day_window_at(ms("2026-06-10T15:00:00Z"), |_| 0);
    assert_eq!(
        (utc.start, utc.end),
        (ms("2026-06-10T00:00:00Z"), ms("2026-06-11T00:00:00Z"))
    );

    // UTC+2: the local day of 23:30 UTC already belongs to the next date.
    let east = day_window_at(ms("2026-06-10T23:30:00Z"), |_| 120);
    assert_eq!(east.start, ms("2026-06-10T22:00:00Z"));
    assert_eq!(east.end, ms("2026-06-11T22:00:00Z"));

    // Spring forward: +1 before 01:00 UTC on 2026-03-29, +2 from then on (Central Europe).
    let change = ms("2026-03-29T01:00:00Z");
    let offset = move |at: UnixMs| if at < change { 60 } else { 120 };
    let day = day_window_at(ms("2026-03-29T12:00:00Z"), offset);
    assert_eq!(
        (day.end.0 - day.start.0) / 3_600_000,
        23,
        "the clock change makes that day 23 hours long"
    );
    let next = day_window_at(ms("2026-03-30T12:00:00Z"), offset);
    assert_eq!(next.start, day.end, "consecutive days tile without a gap");
}

#[test]
pub(super) fn the_system_offset_is_plausible() {
    let off = local_offset_minutes(UnixMs(1_800_000_000_000));
    assert!((-14 * 60..=14 * 60).contains(&off), "{off}");
}

pub(super) fn session(id: u128) -> Session {
    Session {
        id: Uid(id),
        title: "Review".into(),
        stack: None,
        start: LocalTime {
            date: date_new(2026, 11, 3).unwrap(),
            minute: 600,
        },
        duration_min: 30,
        repeat: Repeat::Weekly {
            every: 1,
            days: 0b0000101,
        },
        ends: Ends::Forever,
        cancelled: vec![],
        notes: String::new(),
        kind: Default::default(),
        reminders: Vec::new(),
    }
}
