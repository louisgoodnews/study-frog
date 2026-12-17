use super::*;

/// Rows of a name and a bar: the names share one column and the bars start at the same place and have the same
/// full length, so the bars can be compared by eye. The numbers are in the text, never only in the colour.
pub fn bar_rows(ui: &mut egui::Ui, id: &str, rows: &[BarRow]) {
    let bar_width = ui.available_width().clamp(120.0, 360.0) - 96.0;
    egui::Grid::new(id)
        .num_columns(2)
        .spacing([16.0, 8.0])
        .show(ui, |ui| {
            for r in rows {
                match r.color {
                    Some(c) => {
                        ui.colored_label(c, &r.label);
                        let bar = egui::ProgressBar::new(r.fraction.clamp(0.0, 1.0))
                            .desired_width(bar_width.max(80.0))
                            .desired_height(20.0)
                            .text(RichText::new(&r.text))
                            .fill(c);
                        ui.add(bar);
                    }
                    None => {
                        ui.label(&r.label);
                        super::super::redesign_parts::progress_sized(
                            ui,
                            bar_width.max(80.0),
                            20.0,
                            r.fraction,
                            &r.text,
                        );
                    }
                }
                ui.end_row();
            }
        });
}
