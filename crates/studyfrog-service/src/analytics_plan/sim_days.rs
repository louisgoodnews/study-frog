use super::*;

/// Days the simulated forecast covers (the screen shows 30, 90 or all 365).
pub const SIM_DAYS: usize = 365;

/// Futures simulated for the band.
pub const SIM_TRAJECTORIES: u32 = 16;

/// The exam pacer of one stack.
#[derive(Debug, Clone, PartialEq)]
pub struct StackPace {
    /// The stack.
    pub uid: Uid,
    /// Its folder.
    pub folder: String,
    /// Its title.
    pub title: String,
    /// The exam or due day (days since 1970-01-01).
    pub exam_day: i64,
    /// The plan.
    pub pace: ExamPace,
}

/// The forecast and the pacers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plan {
    /// Expected reviews and minutes per day for [`SIM_DAYS`] days from today.
    pub forecast: Vec<DayLoad>,
    /// The chance of a missed day the forecast assumed.
    pub miss_probability: f32,
    /// New cards a day the forecast assumed.
    pub new_per_day: f32,
    /// The rating mix of the learner.
    pub mix: Option<RatingMix>,
    /// One per stack with an exam or due date ahead.
    pub pacers: Vec<StackPace>,
    /// Workload against desired retention, for the vault and each stack.
    pub cmrr: crate::analytics_cmrr::Cmrr,
}

/// What the deck is built from.
pub struct DeckInput<'a> {
    /// Cards and questions of the index.
    pub facts: &'a [ItemFact],
    /// Paces and the pace index of each folder.
    pub paces: &'a (Vec<Pace>, HashMap<String, u16>),
    /// Items whose last rating was Again.
    pub relearning: &'a HashSet<Uid>,
    /// Stacks by folder, for their scheduler.
    pub stacks: &'a [StackRow],
    /// The vault's scheduler.
    pub scheduler: Scheduler,
    /// Local UTC offset now.
    pub offset: i32,
}

/// The pace index of the stack at `folder`; 0 when the deck has none.
pub(super) fn pace_index(d: &DeckInput, folder: &str) -> u16 {
    d.paces.1.get(folder).copied().unwrap_or(0)
}

/// Whether the stack at `folder` uses the SM-2 scheduler, its own or the deck's.
pub(super) fn sm2_in(d: &DeckInput, folder: &str) -> bool {
    let own = d
        .stacks
        .iter()
        .find(|s| s.folder == folder)
        .and_then(|s| s.scheduler);
    own.unwrap_or(d.scheduler) == Scheduler::Sm2
}

/// The cards of `facts` that pass `keep`: stored states from `rows`, the rest new.
pub fn deck(d: &DeckInput, rows: &[StateRow], keep: impl Fn(&ItemFact) -> bool) -> Vec<SimCard> {
    let by_item = latest_per_item(rows);
    d.facts
        .iter()
        .filter(|f| keep(f))
        .map(|f| {
            let folder = f.stack_path.clone().unwrap_or_default();
            let pace = pace_index(d, &folder);
            match by_item.get(&f.uid) {
                Some(r) => card_of(r, d.offset, d.relearning.contains(&f.uid), pace),
                None => new_card(sm2_in(d, &folder), pace),
            }
        })
        .collect()
}

/// Whether `folder` is `stack` or sits below it.
pub(super) fn in_stack(folder: &str, stack: &str) -> bool {
    folder == stack || folder.starts_with(&format!("{stack}/"))
}

/// The first exam or deadline day after `today` for each stack; fails when the store cannot be read.
pub(super) fn exam_days(
    session: &VaultSession,
    today: i64,
) -> Result<HashMap<Uid, i64>, StoreError> {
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
