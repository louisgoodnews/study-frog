//! The familiarity of a stack: the priority-weighted mean of its items.

use super::*;

/// The weight of an item in its stack's roll-up.
fn weight(priority: Priority) -> f32 {
    match priority {
        Priority::Lowest => 0.5,
        Priority::Low => 0.75,
        Priority::Medium => 1.0,
        Priority::High => 1.5,
        Priority::Highest => 2.0,
    }
}

/// The stack's value: the mean of its items weighted by priority; `None` for no items.
pub fn stack_familiarity(items: &[(Priority, Familiarity)]) -> Option<Familiarity> {
    let total: f32 = items.iter().map(|(p, _)| weight(*p)).sum();
    if items.is_empty() || total <= 0.0 {
        return None;
    }
    let mean = |pick: fn(&Familiarity) -> f32| {
        items.iter().map(|(p, f)| weight(*p) * pick(f)).sum::<f32>() / total
    };
    Some(Familiarity {
        value: mean(|f| f.value),
        confidence: mean(|f| f.confidence),
    })
}
