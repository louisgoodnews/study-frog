use super::*;

pub const DAY: i64 = 86_400_000;

pub const START: i64 = 1_700_000_000_000;

pub const ITEM: Uid = Uid(0xA);

pub struct Dir(pub PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn vault(label: &str, stack_toml: Option<&str>) -> Dir {
    let dir =
        std::env::temp_dir().join(format!("studyfrog-famsched-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("s")).unwrap();
    let w = |p: &str, t: &str| fs::write(dir.join(p), t).unwrap();
    w(
        "s/_stack.md",
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: S\n---\n",
    );
    w(
        "s/a.md",
        "---\nid: 0000000000000000000000000A\nkind: card\ntitle: A\n---\nq\n???\na\n",
    );
    if let Some(t) = stack_toml {
        w("s/_stack.toml", t);
    }
    Dir(dir)
}

pub fn rate(
    conn: &mut Connection,
    (seq, rating, timing): (u32, Rating, Option<(u32, u32)>),
    now: i64,
    settings: &VaultSettings,
) {
    let run = Uid(9);
    let event = RunEvent {
        run,
        seq,
        t_ms: 0,
        item: Some(ITEM),
        kind: RunEventKind::ItemRated(rating),
    };
    let out = StepOutput {
        events: vec![event],
        latency: None,
        dwell_ms: None,
        saved_rating: None,
    };
    let ctx = StepContext {
        run,
        effect: ScheduleEffect::UpdateSchedule,
        state: RunState::Running,
        timing: timing.map(|(answer_ms, expected_ms)| RatingTiming {
            answer_ms,
            expected_ms,
            latency_ms: answer_ms / 2,
            dwell_ms: answer_ms,
            text_words: 12,
            semantic: None,
        }),
    };
    record_step(conn, &ctx, &out, UnixMs(now), settings).unwrap();
}

/// What a chain of ratings at each due date left behind.
pub struct Chain {
    pub intervals: Vec<i64>,
    pub stored: Vec<f32>,
    pub starts: Vec<i64>,
}

/// How a chain is run.
#[derive(Default)]
pub struct Opts {
    pub sm2: bool,
    pub exam_at: Option<i64>,
    /// Sixty hourly views of the item page between the second and third review.
    pub views: bool,
    /// How long each answer was on screen and how long it should take to read, for every rating.
    pub timing: Option<(u32, u32)>,
}
