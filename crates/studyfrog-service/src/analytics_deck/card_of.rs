use super::*;

/// A card from its stored state; the later of FSRS and SM-2 when both exist.
pub fn card_of(row: &StateRow, offset: i32, relearning: bool, pace: u16) -> SimCard {
    let memory = match (row.fsrs, row.sm2) {
        (Some((stability, difficulty)), _) => SimMemory::Fsrs(MemState {
            stability,
            difficulty,
        }),
        (None, Some((ease, repetitions, interval_days))) => SimMemory::Sm2(Sm2State {
            ease,
            repetitions,
            interval_days,
        }),
        (None, None) => SimMemory::Fsrs(MemState {
            stability: 1.0,
            difficulty: 5.0,
        }),
    };
    SimCard {
        memory: Some(memory),
        last_day: day(row.last_ms, offset),
        due_day: day(row.due_ms, offset),
        relearning,
        sm2: row.sm2.is_some(),
        pace,
    }
}

/// A card never reviewed.
pub fn new_card(sm2: bool, pace: u16) -> SimCard {
    SimCard {
        memory: None,
        last_day: 0,
        due_day: 0,
        relearning: false,
        sm2,
        pace,
    }
}

/// One state per item: the most recently reviewed of its rows.
pub fn latest_per_item(rows: &[StateRow]) -> HashMap<Uid, StateRow> {
    let mut out: HashMap<Uid, StateRow> = HashMap::new();
    for r in rows {
        let keep = out.get(&r.item).is_some_and(|o| o.last_ms >= r.last_ms);
        if !keep {
            out.insert(r.item, *r);
        }
    }
    out
}

/// The folder of every card's stack.
pub fn folders(facts: &[ItemFact]) -> HashMap<Uid, String> {
    facts
        .iter()
        .map(|f| (f.uid, f.stack_path.clone().unwrap_or_default()))
        .collect()
}
