//! The familiarity of one item: its value and confidence after the whole history.

use super::*;

/// The value and confidence after the whole history, at `now`. `None` when there is no history.
pub fn familiarity(
    events: &[FamEvent],
    now: UnixMs,
    ctx: &FamContext,
    p: &FamParams,
) -> Option<Familiarity> {
    let mut sorted: Vec<&FamEvent> = events.iter().collect();
    sorted.sort_by_key(|e| sort_key(e));
    let first = at_of(sorted.first()?);
    let (mut f, mut last) = (0.0_f32, first);
    let (mut ratings, mut views, mut last_view) = (0_u32, 0_u32, None::<UnixMs>);
    let (mut longest_gap, mut last_rating) = (0.0_f64, None::<UnixMs>);
    let m = mark_factor(ctx.mark, p);
    for e in sorted {
        f = decay(f, (last, at_of(e)), longest_gap, p);
        last = at_of(e);
        match *e {
            FamEvent::Rating {
                rating,
                answer_ms,
                expected_ms,
                ..
            } => {
                ratings += 1;
                if let Some(prev) = last_rating {
                    longest_gap = longest_gap.max((at_of(e).0 - prev.0) as f64 / MS_PER_DAY);
                }
                last_rating = Some(at_of(e));
                let x = exam_share(at_of(e), ctx.exam, p);
                let s = speed(answer_ms, expected_ms, p.speed_bounds);
                f = rated(f, (rating, s, m * x), p);
            }
            FamEvent::View {
                at,
                active_ms,
                expected_ms,
            } => {
                let apart = last_view.is_none_or(|v| at.0 - v.0 >= p.view_gap_ms);
                if active_ms >= p.min_view_ms && apart {
                    let bounds = (p.view_speed_min, p.speed_bounds.1);
                    let (s, x) = (
                        speed(Some(active_ms), expected_ms, bounds),
                        exam_share(at, ctx.exam, p),
                    );
                    f += p.view_gain * (1.0 - f) * s * x;
                    (views, last_view) = (views + 1, Some(at));
                }
            }
            FamEvent::Hint { .. } => f = hinted(f, p),
            FamEvent::Edit { .. } => {}
        }
    }
    let end = match (ctx.done, ctx.exam) {
        (true, _) => last,
        (false, Some(x)) => UnixMs(now.0.min(x.0.max(last.0))),
        (false, None) => now,
    };
    f = decay(f, (last, end), longest_gap, p);
    let confidence = if ctx.is_note {
        (views as f32 / p.full_confidence.1).min(0.5)
    } else {
        (ratings as f32 / p.full_confidence.0).min(1.0)
    };
    let value = if ctx.is_note { f.min(p.note_cap) } else { f };
    Some(Familiarity {
        value: value.clamp(0.0, 1.0),
        confidence,
    })
}
