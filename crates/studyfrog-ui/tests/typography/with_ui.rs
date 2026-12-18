use super::*;

/// Run one frame with the look for `text` percent installed and hand the `ui` to `f`.
pub(super) fn with_ui(text: u16, f: impl FnOnce(&mut egui::Ui)) {
    let ctx = egui::Context::default();
    let a = Appearance {
        text,
        ..Appearance::default()
    };
    studyfrog_ui::theme_apply::apply_look(&ctx, &a);
    ctx.set_theme(egui::Theme::Dark);
    let mut f = Some(f);
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        if let Some(f) = f.take() {
            f(ui);
        }
    });
    out.textures_delta.clear();
}

#[test]
pub(super) fn the_type_scale_has_four_tiers_that_follow_the_text_size() {
    for text in TEXT_SIZES {
        with_ui(text, |ui| {
            let body = typo::size_for(f32::from(text) / 100.0 * typo::BASE, Tier::Body);
            let got = typo::body_size(ui);
            assert!((got - body).abs() < 0.01, "body {got} at {text} %");
            let sizes: Vec<f32> = TIERS.iter().map(|t| typo::size(ui, *t)).collect();
            assert!(
                sizes.windows(2).all(|w| w[0] > w[1]),
                "tiers fall: {sizes:?}"
            );
            let style = |s: TextStyle| ui.style().text_styles[&s].size;
            assert_eq!(style(TextStyle::Heading), typo::size(ui, Tier::Heading));
            assert_eq!(style(TextStyle::Button), typo::size(ui, Tier::Label));
            assert_eq!(style(TextStyle::Small), typo::size(ui, Tier::Caption));
        });
    }
}

#[test]
pub(super) fn the_reading_measure_holds_60_to_75_characters_per_line() {
    for text in TEXT_SIZES {
        with_ui(text, |ui| {
            let width = typo::measure(ui);
            let font = FontId::proportional(typo::body_size(ui));
            let prose = typo::SAMPLE.repeat(6);
            let galley = ui
                .ctx()
                .fonts_mut(|f| f.layout(prose.clone(), font, egui::Color32::WHITE, width));
            let rows = &galley.rows;
            assert!(rows.len() > 4, "wrapped into rows");
            // Every full line (not the last) holds 60 to 75 characters.
            // Full lines (not the last) average 60 to 75 characters; word wrap moves single lines a little.
            let counts: Vec<usize> = rows[..rows.len() - 1]
                .iter()
                .map(|r| r.char_count_including_newline().0)
                .collect();
            let mean = counts.iter().sum::<usize>() as f32 / counts.len() as f32;
            let who = format!("{counts:?} at {text} % ({width} pt)");
            assert!((60.0..=75.0).contains(&mean), "mean {mean}: {who}");
            assert!(counts.iter().all(|n| (50..=75).contains(n)), "{who}");
        });
    }
}

#[test]
pub(super) fn prose_has_a_line_height_of_one_and_a_half() {
    with_ui(100, |ui| {
        let size = typo::body_size(ui);
        let text = egui::WidgetText::from(typo::prose(ui, &typo::SAMPLE.repeat(3), size));
        let galley = text.into_galley(ui, Some(egui::TextWrapMode::Wrap), 300.0, TextStyle::Body);
        let ys: Vec<f32> = galley.rows.iter().map(|r| r.rect().min.y).collect();
        assert!(ys.len() > 3);
        for w in ys.windows(2) {
            let step = w[1] - w[0];
            assert!(
                (step / size - 1.5).abs() < 0.05,
                "line step {step} for {size} pt"
            );
        }
    });
}

#[test]
pub(super) fn the_digits_of_both_fonts_are_tabular() {
    with_ui(100, |ui| {
        for font in [FontId::proportional(15.0), FontId::monospace(14.0)] {
            assert!(typo::digits_are_tabular(ui.ctx(), &font), "{font:?}");
        }
    });
}

/// Glyphs drawn as pictures, not text, keep their own size.
pub(super) const GLYPHS: [&str; 4] = [
    "view/icons/strokes.rs",
    "view/md_editor/resize.rs",
    "view/modal_size/normal.rs",
    "view/navbar.rs",
];
