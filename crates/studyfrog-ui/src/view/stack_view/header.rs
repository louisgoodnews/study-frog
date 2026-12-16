//! The top of a stack's page: the breadcrumb, the headline and the secondary actions.

use super::*;

/// The stacks above `stack`, outermost first.
fn ancestors<'a>(stacks: &'a [StackRow], stack: &StackRow) -> Vec<&'a StackRow> {
    let mut chain = Vec::new();
    let mut at = stack.parent.as_deref();
    while let Some(folder) = at {
        let Some(s) = stacks.iter().find(|s| s.folder == folder) else {
            break;
        };
        chain.push(s);
        at = s.parent.as_deref();
    }
    chain.reverse();
    chain
}

/// The trail above the title: All items, then each ancestor stack as a link.
pub(super) fn breadcrumb(
    stacks: &[StackRow],
    stack: &StackRow,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .link("All items")
            .on_hover_text("Shows the items of every stack.")
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::Select(Selection::Nothing)));
        }
        for a in ancestors(stacks, stack) {
            ui.label("/");
            if ui
                .link(&a.title)
                .on_hover_text("Opens this stack.")
                .clicked()
            {
                out.push(Msg::Browse(MsgBrowse::Select(Selection::Stack(
                    a.folder.clone(),
                ))));
            }
        }
    });
}

/// The height of the stack's headline panel, in points.
const HEADER_HEIGHT: f32 = 120.0;

/// The stack's headline: its title and the one primary action, Start rehearsal, on the gradient (EPIC-070).
pub(super) fn headline(stack: &StackRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(&stack.title)
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
        ui.add_space(10.0);
        let start = egui::Button::new(RichText::new("Start rehearsal").color(s.gradient[0]))
            .fill(s.gradient_text)
            .min_size(egui::vec2(0.0, crate::theme::MIN_TARGET));
        if ui
            .add(start)
            .on_hover_text("Starts a rehearsal with the current settings.")
            .clicked()
        {
            out.push(Msg::Home(HomeMsg::RehearseStack(stack.folder.clone())));
        }
    });
}

/// The secondary actions under the headline: New item and the More menu.
pub(super) fn actions(state: &State, stack: &StackRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .button("New item")
            .on_hover_text("Starts a new item in this stack.")
            .clicked()
        {
            out.push(Msg::Modal(ModalMsg::OpenCreate));
        }
        more_actions(state, stack, ui, out);
    });
}
