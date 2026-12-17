use super::*;

/// Start or resume the phase.
pub fn start(f: &mut Focus, now: f64, wall_ms: i64) {
    if f.since.is_none() {
        f.since = Some(now);
    }
    if f.phase == Phase::Work && f.started_ms.is_none() {
        f.started_ms = Some(wall_ms);
    }
}

/// Pause, keeping what has run.
pub fn pause(f: &mut Focus, now: f64) {
    f.banked = elapsed(f, now);
    f.since = None;
}

/// Back to a stopped work phase; finished blocks are kept.
pub fn reset(f: &mut Focus) {
    f.phase = Phase::Work;
    f.since = None;
    f.banked = 0.0;
    f.started_ms = None;
}

/// End the break now and start the next work block.
pub fn skip_break(f: &mut Focus, now: f64, wall_ms: i64) {
    if f.phase != Phase::Work {
        reset(f);
        start(f, now, wall_ms);
    }
}

/// Choose the phase lengths; a running timer keeps running with the new length.
pub fn set_preset(f: &mut Focus, p: Preset) {
    f.preset = Preset {
        work: p.work.clamp(1, 600),
        short: p.short.clamp(1, 120),
        long: p.long.clamp(1, 240),
    };
}

/// Advance to `now`: a finished work block becomes a break (stopped, waiting for the user) and is
/// returned to be recorded; a finished break becomes a stopped work phase.
pub fn tick(f: &mut Focus, now: f64, wall_ms: i64) -> Option<FocusLog> {
    if !is_running(f) || elapsed(f, now) < phase_seconds(f) {
        return None;
    }
    let was = f.phase;
    let worked = elapsed(f, now);
    let started = f.started_ms.unwrap_or(wall_ms - (worked * 1000.0) as i64);
    reset(f);
    if was != Phase::Work {
        return None;
    }
    f.blocks += 1;
    f.phase = if f.blocks.is_multiple_of(LONG_EVERY) {
        Phase::LongBreak
    } else {
        Phase::ShortBreak
    };
    let log = FocusLog {
        started_ms: started,
        ended_ms: wall_ms,
        minutes: (worked / 60.0).round() as u32,
        stack: f.stack.clone(),
    };
    f.done = Some(log.clone());
    Some(log)
}
