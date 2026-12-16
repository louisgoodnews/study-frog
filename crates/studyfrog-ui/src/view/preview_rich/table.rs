//! Pipe tables of the preview: a bold header row, then the rows, striped, with each column aligned.
use eframe::egui::{self, Align, Layout, RichText, TextFormat, TextStyle, text::LayoutJob};
use studyfrog_md::blocks::{Align as Column, Row, Span, plain_text};

use super::hue_color_in;
use crate::msg::Msg;
use crate::theme::palette_of;
use crate::view::preview::spans_line;

/// The egui alignment of a column: centred, right, or left as the default.
fn alignment(c: Column) -> Align {
    match c {
        Column::Center => Align::Center,
        Column::Right => Align::Max,
        Column::Left | Column::None => Align::Min,
    }
}

/// A centred or right-aligned cell is one laid-out text, so its alignment holds when it wraps.
fn aligned_cell(ui: &mut egui::Ui, spans: &[Span], align: Align) {
    let mut job = LayoutJob {
        halign: align,
        ..LayoutJob::default()
    };
    job.wrap.max_width = ui.available_width();
    for span in spans {
        let mut format = TextFormat::simple(
            TextStyle::Body.resolve(ui.style()),
            ui.visuals().text_color(),
        );
        format.underline = if span.style.underline {
            egui::Stroke::new(1.0, format.color)
        } else {
            egui::Stroke::NONE
        };
        format.italics = span.style.italic;
        if span.style.bold {
            format.color = palette_of(ui).text;
        }
        if let Some(hue) = span.style.color {
            format.color = hue_color_in(ui, hue);
        }
        job.append(&span.text, 0.0, format);
    }
    ui.label(job);
}

/// One cell: header cells in bold, left-aligned body cells as wrapping text, others aligned.
fn cell(ui: &mut egui::Ui, spans: &[Span], (column, header): (Column, bool), out: &mut Vec<Msg>) {
    let align = alignment(column);
    if align == Align::Min && !header {
        ui.scope(|ui| spans_line(ui, spans, None, out));
    } else if align == Align::Min {
        ui.label(RichText::new(plain_text(spans)).strong());
    } else {
        ui.with_layout(Layout::top_down(align), |ui| {
            if header {
                ui.label(RichText::new(plain_text(spans)).strong());
            } else {
                aligned_cell(ui, spans, align);
            }
        });
    }
}

/// A pipe table: a header row in bold, then the rows, striped.
pub fn table(
    ui: &mut egui::Ui,
    (aligns, header, rows): (&[Column], &Row, &[Row]),
    out: &mut Vec<Msg>,
) {
    let id = ui.next_auto_id();
    egui::Grid::new(id)
        .striped(true)
        .spacing([14.0, 4.0])
        .show(ui, |ui| {
            let column = |i: usize| aligns.get(i).copied().unwrap_or(Column::None);
            for (i, c) in header.iter().enumerate() {
                cell(ui, c, (column(i), true), out);
            }
            ui.end_row();
            for row in rows {
                for (i, c) in row.iter().enumerate() {
                    cell(ui, c, (column(i), false), out);
                }
                ui.end_row();
            }
        });
    ui.add_space(4.0);
}
