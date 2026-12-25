//! Cached KPI and half-life summary formatting for the survival report.

use studyfrog_report::retention_survival::{RateCount, SurvivalReport, predicted_of, rate_of};

use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{fmt_buf, text, text_args};

/// Cache key and formatted KPI + half-life lines for the survival card.
pub(super) struct CachedSummary {
    pub(super) cat: usize,
    pub(super) counts: [RateCount; 6],
    pub(super) half_lives: [Option<u32>; 3],
    pub(super) kpis: [String; 6],
    pub(super) halflife: Option<String>,
}

/// Extracts the exact comparison key of a survival summary.
pub(super) fn summary_key(s: &SurvivalReport) -> ([RateCount; 6], [Option<u32>; 3]) {
    (
        [
            s.true_retention,
            s.young,
            s.mature,
            s.early,
            s.on_time,
            s.overdue,
        ],
        [
            s.half_life_days.map(f32::to_bits),
            s.model_half_life_days.map(f32::to_bits),
            s.memory_scale.map(f32::to_bits),
        ],
    )
}

/// Writes one line comparing a group's measured recall with the FSRS expected recall, or says there are no reviews yet.
fn kpi_line(name: &str, c: &RateCount, lang: &LangState) -> String {
    match (rate_of(c), predicted_of(c)) {
        (Some(r), Some(p)) => {
            let (mut b0, mut b1, mut b2) = ([0_u8; 24], [0_u8; 24], [0_u8; 24]);
            let rate = fmt_buf(&mut b0, format_args!("{:.0}", r * 100.0));
            let reviews = fmt_buf(&mut b1, format_args!("{}", c.reviews));
            let predicted = fmt_buf(&mut b2, format_args!("{:.0}", p * 100.0));
            text_args(
                lang,
                "reports-survival-kpi",
                &[
                    ("name", name),
                    ("rate", rate),
                    ("reviews", reviews),
                    ("predicted", predicted),
                ],
            )
        }
        _ => text_args(lang, "reports-survival-kpi-empty", &[("name", name)]),
    }
}

/// Builds the 6 KPI lines and optional half-life line for `s`.
pub(super) fn build_summary(cat: usize, s: &SurvivalReport, lang: &LangState) -> CachedSummary {
    let (counts, half_lives) = summary_key(s);
    let keys = [
        "reports-survival-heading",
        "reports-survival-kpi-young",
        "reports-survival-kpi-mature",
        "reports-survival-kpi-early",
        "reports-survival-kpi-on-time",
        "reports-survival-kpi-overdue",
    ];
    let kpis = std::array::from_fn(|i| kpi_line(&text(lang, keys[i]), &counts[i], lang));
    let (mut b0, mut b1, mut b2) = ([0_u8; 24], [0_u8; 24], [0_u8; 24]);
    let halflife = match (s.half_life_days, s.model_half_life_days, s.memory_scale) {
        (Some(h), Some(m), Some(k)) => Some(text_args(
            lang,
            "reports-survival-halflife",
            &[
                ("half", fmt_buf(&mut b0, format_args!("{h:.0}"))),
                ("model", fmt_buf(&mut b1, format_args!("{m:.0}"))),
                ("scale", fmt_buf(&mut b2, format_args!("{k:.2}"))),
            ],
        )),
        (_, Some(m), _) => Some(text_args(
            lang,
            "reports-survival-halflife-fsrs",
            &[("model", fmt_buf(&mut b0, format_args!("{m:.0}")))],
        )),
        _ => None,
    };
    CachedSummary {
        cat,
        counts,
        half_lives,
        kpis,
        halflife,
    }
}
