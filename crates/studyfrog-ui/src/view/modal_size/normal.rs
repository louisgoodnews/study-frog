use super::*;
use crate::model::ui_language::{LangState, label};

/// Standard width of the create dialog.
pub const NORMAL: f32 = 620.0;

/// The smallest width of the create dialog, in points.
pub(in super::super) const MIN_WIDTH: f32 = 480.0;

/// Returns the id under which the create dialog remembers its width for the given kind of item.
pub(in super::super) fn width_id(kind: NewKind) -> Id {
    Id::unique("create-dialog-width").with(if kind == NewKind::Note {
        "note"
    } else {
        "normal"
    })
}

/// The widest the dialog can be inside the window.
pub fn widest(ctx: &Context) -> f32 {
    (ctx.content_rect().width() - 40.0).max(MIN_WIDTH)
}

/// Reset dialog size state when closing or switching kinds in the create modal.
pub fn reset(ctx: &Context) {
    ctx.data_mut(|d| {
        d.remove_temp::<f32>(width_id(NewKind::Note));
        d.remove_temp::<f32>(width_id(NewKind::Card));
    });
}

/// The width of the dialog: what the user dragged it to, else a normal one (wide for a note).
pub fn width(ctx: &Context, kind: NewKind) -> f32 {
    let own = ctx.data(|d| d.get_temp::<f32>(width_id(kind)));
    own.unwrap_or(if kind == NewKind::Note {
        widest(ctx)
    } else {
        NORMAL
    })
    .clamp(MIN_WIDTH, widest(ctx))
}

/// Set the temporary width of the create dialog.
pub fn set_width(ctx: &Context, kind: NewKind, w: f32) {
    let w = w.clamp(MIN_WIDTH, widest(ctx));
    ctx.data_mut(|d| d.insert_temp(width_id(kind), w));
}

/// Draws the Cancel and Create buttons of the create dialog and sends the choice.
pub(in super::super) fn window_buttons(
    ctx: &Context,
    f: &CreateForm,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
        if icon_button(ui, Glyph::Close, &label(lang, "ui-modals-close"), false).clicked() {
            out.push(Msg::Modal(ModalMsg::Close));
        }
        let wide = width(ctx, f.kind) > NORMAL + 50.0;
        let name_key = if wide {
            "ui-modals-size-shrink"
        } else {
            "ui-modals-size-enlarge"
        };
        if ui
            .button(label(lang, name_key))
            .on_hover_text(label(lang, "ui-modals-size-toggle-hint"))
            .clicked()
        {
            set_width(ctx, f.kind, if wide { NORMAL } else { widest(ctx) });
        }
        ui.menu_button(label(lang, "ui-modals-size-more"), |ui| {
            if ui
                .button(label(lang, "ui-modals-size-import"))
                .on_hover_text(label(lang, "ui-modals-size-import-hint"))
                .clicked()
            {
                let open = crate::transfer_ui::TransferMsg::Open(
                    crate::transfer_ui::Tab::Import,
                    f.parent.clone(),
                );
                out.push(Msg::Library(crate::library_ui::LibraryMsg::Transfer(open)));
                ui.close();
            }
            if ui
                .button(label(lang, "ui-modals-size-add-pdf"))
                .on_hover_text(label(lang, "ui-modals-size-add-pdf-hint"))
                .clicked()
            {
                let folder = f.parent.clone().unwrap_or_default();
                let add = crate::pdf_library_types::LibraryMsg::AddTo(folder);
                out.push(Msg::Pdf(crate::pdf_types::PdfMsg::Library(add)));
                out.push(Msg::Modal(ModalMsg::Close));
                ui.close();
            }
        })
        .response
        .on_hover_text(label(lang, "ui-modals-size-more-hint"));
    });
}

/// A grip at the lower left that widens the dialog when dragged, or with the arrow keys when focused.
pub(in super::super) fn grip(kind: NewKind, lang: &LangState, ui: &mut egui::Ui) {
    let (rect, r) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click_and_drag());
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "::",
        egui::FontId::monospace(14.0),
        ui.visuals().weak_text_color(),
    );
    let a11y = label(lang, "ui-modals-size-resize-a11y");
    r.widget_info(move || WidgetInfo::labeled(Role::Button, true, a11y.as_ref()));
    let key = ui.input(|i| {
        i.key_pressed(egui::Key::ArrowRight) as i8 - i.key_pressed(egui::Key::ArrowLeft) as i8
    });
    let step = if r.has_focus() {
        f32::from(key) * 40.0
    } else {
        0.0
    };
    let drag = if r.dragged() {
        r.drag_delta().x * 2.0
    } else {
        0.0
    };
    if step != 0.0 || drag != 0.0 {
        let now = width(ui.ctx(), kind);
        set_width(ui.ctx(), kind, now + step + drag);
    }
}

/// Compact redesign card frame for modal sections without vertical bloat.
pub(in super::super) fn modal_card<R>(
    ui: &mut egui::Ui,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let s = crate::theme::style::style_of(&crate::theme::palette_of(ui));
    egui::Frame::new()
        .fill(s.card)
        .stroke(egui::Stroke::new(1.0, s.card_edge))
        .corner_radius(egui::CornerRadius::same(crate::theme::style::CARD_RADIUS))
        .inner_margin(egui::Margin::same(8))
        .show(ui, add)
        .inner
}
