use super::*;

/// Build a not-yet-started run: reads items, schedules and stack limits from the index and applies
/// the plan. No file is read.
pub fn new_run(conn: &Connection, req: NewRun, vault: &VaultSettings) -> Result<Run, StoreError> {
    let homes = stack_homes(conn)?;
    let sched = load_stack_schedules(conn, |stack| scheduler_for(vault, homes.get(&stack)))?;
    let budgets = Budgets {
        global: req.global_budget,
        per_stack: stack_budgets(conn, req.day)?,
    };
    let mut items = load_indexed_items(conn)?;
    if req.plan.filter.stacks.is_empty() {
        let expired = expired_stacks(conn, today_of(req.day))?;
        items = without_expired(items, &expired);
    }
    if req.plan.filter.cloze_only {
        items.retain(|it| it.cloze);
    }
    let plan = with_threshold(req.plan.clone(), vault);
    let fams = if needs_familiarity(&plan) {
        reference_familiarities(conn, &items, req.now)?
    } else {
        HashMap::new()
    };
    let effective_now = UnixMs(req.now.0.max(req.day.end.0.saturating_sub(1)));
    let queue = build_queue(
        &candidates(&items, (&sched, &req.plan.filter.stacks), &fams),
        &plan,
        effective_now,
        &budgets,
        &params_for(vault, None),
    );
    Ok(Run {
        uid: req.uid,
        mode: req.mode,
        plan: req.plan,
        queue,
        state: RunState::Idle,
        started_at: None,
    })
}

/// How many items a run with this request would contain.
pub fn preview_queue(
    conn: &Connection,
    req: NewRun,
    vault: &VaultSettings,
) -> Result<usize, StoreError> {
    new_run(conn, req, vault).map(|run| run.queue.len())
}
