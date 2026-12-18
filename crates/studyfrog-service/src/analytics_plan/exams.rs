use super::*;

/// Maps each item to the day of the exam that covers it, from the stored study sessions.
fn exam_days(session: &VaultSession, today: i64) -> Result<HashMap<Uid, i64>, StoreError> {
    let mut out: HashMap<Uid, i64> = HashMap::new();
    for s in load_sessions(&session.conn)? {
        let Some(stack) = s
            .stack
            .filter(|_| matches!(s.kind, EventKind::Exam | EventKind::Deadline))
        else {
            continue;
        };
        let day = date_to_days(s.start.date);
        if day > today && out.get(&stack).is_none_or(|d| day < *d) {
            out.insert(stack, day);
        }
    }
    Ok(out)
}

/// The pacing figures of a deck's items, for the planning analysis.
fn pacers(
    session: &VaultSession,
    (d, all): (&DeckInput, &[StateRow]),
    mix: RatingMix,
    today: i64,
    p: &Params,
) -> Result<Vec<StackPace>, StoreError> {
    let mut out = Vec::new();
    for (stack, exam_day) in exam_days(session, today)? {
        let Some(row) = d.stacks.iter().find(|s| s.uid == stack) else {
            continue;
        };
        let own: Vec<StateRow> = all.iter().filter(|r| r.stack == stack).copied().collect();
        let cards = deck(d, &own, |f| {
            in_stack(f.stack_path.as_deref().unwrap_or(""), &row.folder)
        });
        let input = studyfrog_report::exam_pacer::PacerInput {
            pace: d.paces.0[usize::from(pace_index(d, &row.folder))],
            ..pacer_input(today, exam_day, mix)
        };
        if let Some(pace) = exam_pace(&cards, &input, p) {
            out.push(StackPace {
                uid: stack,
                folder: row.folder.clone(),
                title: row.title.clone(),
                exam_day,
                pace,
            });
        }
    }
    out.sort_by(|a, b| a.exam_day.cmp(&b.exam_day).then(a.folder.cmp(&b.folder)));
    Ok(out)
}

/// The forecast and the pacers at `today`.
pub fn plan_of(
    session: &VaultSession,
    h: &crate::analytics::History,
    samples: &[studyfrog_report::session_log::SessionSample],
    starts: &HashMap<Uid, i64>,
    (today, offset): (i64, i32),
    p: &Params,
) -> Result<Plan, StoreError> {
    let facts = studyfrog_store::analytics_rows::load_item_facts(&session.conn)?;
    let pace_list = paces(h.rows, samples, starts, &folders(&facts));
    let mut last: HashMap<Uid, Rating> = HashMap::new();
    h.rows
        .iter()
        .for_each(|r| _ = last.insert(r.item, r.rating));
    let relearning: HashSet<Uid> = last
        .into_iter()
        .filter(|x| x.1 == Rating::Again)
        .map(|x| x.0)
        .collect();
    let stacks = load_overview(&session.conn)?.stacks;
    let d = DeckInput {
        facts: &facts,
        paces: &pace_list,
        relearning: &relearning,
        stacks: &stacks,
        scheduler: current_settings(session).scheduler,
        offset,
    };
    let (primary, all) = (
        load_state_rows(&session.conn, true)?,
        load_state_rows(&session.conn, false)?,
    );
    let cards = deck(&d, &primary, |_| true);
    let mix = rating_mix(h.rows);
    let setup = SimSetup {
        today,
        days: SIM_DAYS,
        trajectories: SIM_TRAJECTORIES,
        seed: 1,
        miss_probability: miss_probability(h.rows, today, offset),
        new_per_day: new_per_day(h.rows, today, offset),
        new_days: SIM_DAYS,
        mix,
        paces: pace_list.0.clone(),
    };
    Ok(Plan {
        forecast: simulate_forecast(&cards, &setup, p),
        miss_probability: setup.miss_probability,
        new_per_day: setup.new_per_day,
        mix: Some(mix),
        pacers: pacers(session, (&d, &all), mix, today, p)?,
        cmrr: crate::analytics_cmrr::cmrr_of(session, &d, (&primary, &all), &setup, p)?,
    })
}
