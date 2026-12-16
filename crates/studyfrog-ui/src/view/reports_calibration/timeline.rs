//! The performance-over-time part of the calibration report: one card per day with its bars for
//! self-rating, accuracy and familiarity, and the gap between rating and accuracy.
use eframe::egui;
use studyfrog_core::civil::format_date;
use studyfrog_report::calibration::{CalibrationBucket, CalibrationReport};

/// One labelled bar of a day, with its value as text on the bar.
fn bar(ui: &mut egui::Ui, label: &str, fraction: f32, text: String) {
    ui.horizontal(|ui| {
        ui.label(label);
        crate::view::redesign_parts::progress_sized(ui, 160.0, 18.0, fraction, &text);
    });
}

/// The timeline section: its heading, a note, and one card per day, newest first.
pub(super) fn over_time(cal: &CalibrationReport, ui: &mut egui::Ui) {
    crate::view::kit::section(ui, "Performance over time");
    crate::view::kit::reading(ui, |ui| {
        ui.weak("Self-rated grasp alongside measured accuracy and familiarity for each day.")
    });

    if cal.buckets.is_empty() {
        ui.label("No timeline data recorded yet.");
        return;
    }

    ui.add_space(6.0);
    for b in cal.buckets.iter().rev() {
        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            bucket_row(ui, b);
        });
        ui.add_space(6.0);
    }
}

/// One day's card content: the date and counts, the three bars, and the gap in words.
fn bucket_row(ui: &mut egui::Ui, b: &CalibrationBucket) {
    let date_str = format_date(b.date);
    ui.horizontal(|ui| {
        ui.strong(format!("{date_str}:"));
        ui.weak(format!("{} reviews, {} entries", b.reviews, b.entries));
    });

    ui.horizontal_wrapped(|ui| {
        if let Some(s) = b.self_score {
            bar(ui, "Self-rating: ", s, format!("{:.0} %", s * 100.0));
        } else {
            ui.label("Self-rating: –");
        }

        if let Some(a) = b.accuracy {
            bar(ui, "Accuracy: ", a, format!("{:.0} %", a * 100.0));
        } else {
            ui.label("Accuracy: –");
        }

        if let Some(f) = b.familiarity {
            bar(ui, "Familiarity: ", f, format!("{:.0} %", f * 100.0));
        }
    });

    if let Some(g) = b.gap {
        let side = if g > 0.05 {
            "overconfident"
        } else if g < -0.05 {
            "underconfident"
        } else {
            "well calibrated"
        };
        ui.weak(format!("Gap: {:+0.1} % ({side})", g * 100.0));
    }
}
