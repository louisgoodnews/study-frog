use super::*;

/// The answer letters shown in the contrast drill, in order.
pub(in super::super) const LETTERS: [&str; 4] = ["A", "B", "C", "D"];

/// Draws the prompt of one contrast item with the choice of its matching distinction.
pub(in super::super) fn match_column(c: &Contrast, i: usize, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let item = &c.items[i];
    ui.label(
        RichText::new(&item.prompt)
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
    );
    ui.horizontal_wrapped(|ui| {
        ui.weak("Its answer:");
        for (k, letter) in LETTERS.iter().enumerate().take(c.order.len()) {
            let r = ui.selectable_label(c.picks[i] == Some(k), *letter);
            let name = format!("Answer {letter} for {}", item.prompt);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
            if r.clicked() {
                out.push(msg(ContrastMsg::Pick(i, k)));
            }
        }
    });
    if c.checked {
        let ok = right(c)[i];
        let p = palette_of(ui);
        let (word, color) = if ok {
            ("Right", p.success)
        } else {
            ("Not this one", p.danger)
        };
        ui.label(RichText::new(word).color(color).strong());
    }
}

/// Draws the answers of the contrast drill in their shuffled order, each with its letter.
pub(in super::super) fn answers(c: &Contrast, ui: &mut egui::Ui) {
    for (k, item) in c.order.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{}:", LETTERS[k])).strong());
            ui.label(&c.items[*item].answer);
        });
    }
}

/// Draws the reveal of one contrast item with the other items it is contrasted with.
pub(in super::super) fn reveal_column(c: &Contrast, i: usize, ui: &mut egui::Ui) {
    let item = &c.items[i];
    let others: Vec<&str> = c
        .items
        .iter()
        .enumerate()
        .filter(|(j, _)| *j != i)
        .map(|(_, x)| x.answer.as_str())
        .collect();
    ui.label(RichText::new(&item.title).strong());
    ui.weak(&item.prompt);
    ui.label(&item.answer);
    let own = own_words(&item.answer, &others);
    if !own.is_empty() {
        ui.label(
            RichText::new(format!("Only here: {}", own.join(", "))).color(palette_of(ui).accent),
        );
    }
}

/// Draws the distinction text box and the button that keeps the distinction.
pub(in super::super) fn keep(c: &Contrast, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let prompt = ui.label("What is the key difference that distinguishes them?");
    let mut text = c.distinction.clone();
    let edit = egui::TextEdit::multiline(&mut text)
        .desired_rows(2)
        .desired_width(f32::INFINITY);
    if ui.add(edit).labelled_by(prompt.id).changed() {
        out.push(msg(ContrastMsg::Distinction(text)));
    }
    ui.horizontal_wrapped(|ui| {
        for (t, name) in [
            (ContrastTarget::Hints, "Add it as a hint to each item"),
            (ContrastTarget::Note, "Create or update a comparison note"),
        ] {
            if ui.radio(c.target == t, name).clicked() {
                out.push(msg(ContrastMsg::Target(t)));
            }
        }
    });
    let ready = !c.busy && !c.distinction.trim().is_empty();
    if ui
        .add_enabled_ui(ready, |ui| {
            kit::primary_button(ui, "Keep the distinction")
                .on_hover_text("Keeps both, as separate items.")
        })
        .inner
        .clicked()
    {
        out.push(msg(ContrastMsg::Save));
    }
    if let Some(s) = &c.saved {
        ui.weak(s);
    }
}
