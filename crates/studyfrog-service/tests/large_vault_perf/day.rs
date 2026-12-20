use super::*;

pub(super) const DAY: i64 = 86_400_000;

pub(super) const START: i64 = 1_700_000_000_000;

pub(super) const REVIEWS_PER_ITEM: i64 = 10;

/// Cards without reviews, rated as first answers in the measurement (half with the switch on, half off).
pub(super) const NEW_CARDS: usize = 40;

pub(super) fn large_n() -> usize {
    std::env::var("STUDYFROG_LARGE_N")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000)
}

/// A vault of `n` cards in one stack, each with `REVIEWS_PER_ITEM` reviews written straight to the
/// table (the rating path would be too slow to build it).
pub(super) fn build(n: usize) -> std::path::PathBuf {
    let untimed = std::env::var("STUDYFROG_LARGE_UNTIMED").is_ok();
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-large-{n}{}",
        if untimed { "-untimed" } else { "" }
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("s")).unwrap();
    fs::write(
        dir.join("s/_stack.md"),
        format!(
            "---\nid: {}\nkind: stack\ntitle: S\n---\n",
            format_ulid(Uid(1))
        ),
    )
    .unwrap();
    // The new cards rated below exist as files: a rating only reaches the lookup inside a stack.
    for i in 0..n + NEW_CARDS {
        let body = format!(
            "---\nid: {}\nkind: card\ntitle: C{i}\n---\nq {i}\n???\na {i}\n",
            format_ulid(Uid(1_000 + i as u128))
        );
        fs::write(dir.join(format!("s/c{i}.md")), body).unwrap();
    }
    let (session, _) = open_vault(dir.to_str().unwrap()).unwrap();
    let mut conn = session.conn;
    let tx = conn.transaction().unwrap();
    {
        let mut stmt = tx
            .prepare(
                "INSERT INTO review (item_uid, rating, at_ms, elapsed_days, answer_ms, expected_ms) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .unwrap();
        for i in 0..n {
            let uid = format_ulid(Uid(1_000 + i as u128));
            for k in 0..REVIEWS_PER_ITEM {
                stmt.execute(params![
                    uid,
                    (k % 4 + 1),
                    START + k * DAY + i as i64 * 1_000,
                    if k == 0 { 0.0 } else { 1.0 },
                    if untimed {
                        None
                    } else {
                        Some(3_000 + (i % 7) as i64 * 500)
                    },
                    4_000,
                ])
                .unwrap();
            }
        }
    }
    tx.commit().unwrap();
    dir
}

pub(super) fn rate_new(
    conn: &mut rusqlite::Connection,
    item: Uid,
    settings: &VaultSettings,
    now: i64,
) {
    // Each new card gets its own run, so the run events do not collide.
    let run = item;
    let out = StepOutput {
        events: vec![RunEvent {
            run,
            seq: 0,
            t_ms: 0,
            item: Some(item),
            kind: RunEventKind::ItemRated(Rating::Good),
        }],
        latency: None,
        dwell_ms: None,
        saved_rating: None,
    };
    let ctx = StepContext {
        run,
        effect: ScheduleEffect::UpdateSchedule,
        state: RunState::Running,
        timing: Some(RatingTiming {
            answer_ms: 3_000,
            expected_ms: 4_000,
            latency_ms: 1_000,
            dwell_ms: 3_000,
            text_words: 0,
            semantic: None,
        }),
    };
    record_step(conn, &ctx, &out, UnixMs(now), settings).unwrap();
}
