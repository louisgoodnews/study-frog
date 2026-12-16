//! The page of a stack: draws the headline, the tab bar and the screen of the chosen tab.

use super::*;

/// The page.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Selection::Stack(folder) = &state.browser.selection else {
        return;
    };
    let Some(vault) = &state.vault else { return };
    let Some(stack) = vault.overview.stacks.iter().find(|s| s.folder == *folder) else {
        return;
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            breadcrumb(&vault.overview.stacks, stack, ui, out);
            headline(stack, ui, out);
            ui.add_space(12.0);
            actions(state, stack, ui, out);
            crate::view::status_ui::summary(ui, &state.browser.status_counts);
            crate::view::stack_achievements::badge(state, stack.uid, ui, out);
            ui.add_space(6.0);
            tab_bar(state, folder, ui, out);
            ui.separator();
            match tab_of(&state.app, folder) {
                StackTab::Summary => crate::view::stack_summary_view::draw(state, folder, ui, out),
                StackTab::List => list_tab(state, folder, ui, out),
                StackTab::Roadmap => crate::view::stack_roadmap_view::draw(state, folder, ui, out),
                StackTab::Board => crate::view::stack_board_view::draw(state, folder, ui, out),
                StackTab::Calendar => {
                    let scope = stack.uid;
                    crate::view::calendar::draw_scoped(state, Some(scope), ui, out);
                }
                StackTab::Reports => crate::view::stack_reports_view::draw(state, folder, ui, out),
                StackTab::Goals => crate::view::stack_goals_view::draw(state, folder, ui, out),
                StackTab::Substacks => crate::view::stack_tree_view::draw(state, folder, ui, out),
                StackTab::Backlog => crate::view::stack_backlog_view::draw(state, folder, ui, out),
            }
        });
}

/// The List tab: the due items, the sub-stacks, the item list and the PDFs of the stack.
fn list_tab(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    crate::view::items::due_row(state, ui, out);
    crate::view::items::child_stacks(state, ui, out);
    crate::view::items::list(state, ui, out);
    crate::view::library_pdfs::stack_section(state, folder, ui, out);
}
