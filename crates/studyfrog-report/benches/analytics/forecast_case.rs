//! The simulated forecast of a deck.

use super::*;

pub(super) fn forecasts(c: &mut Criterion) {
    use studyfrog_report::forecast_sim::simulate_forecast;
    let (cards, p) = (deck(5_000), params_default());
    for (days, n) in [(90, 16), (365, 16)] {
        let s = sim_setup(days, n);
        c.bench_function(
            &format!("forecast of 5,000 cards, {days} days, {n} futures"),
            |b| {
                b.iter(|| simulate_forecast(black_box(&cards), &s, &p));
            },
        );
    }
}
