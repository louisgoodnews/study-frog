//! The side column of the item page: a tabbed notebook view organizing item details
//! into Properties, Schedule, Relations, and Learning tabs.

mod choice_view;
mod color_row;
mod tab_comments;
mod tab_learning;
mod tab_properties;
mod tab_relations;
mod tab_schedule;

use eframe::egui::{self, Role, WidgetInfo};
use studyfrog_md::doc::Doc;

use crate::editor::Editor;
use crate::msg::Msg;
use crate::state::State;
use crate::view::{gradient_panel, kit};

/// The tabs of the item details notebook.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DetailsTab {
    #[default]
    Properties,
    Schedule,
    Relations,
    Learning,
    Comments,
}

/// The tabs shown for a stack in the item details.
const STACK_TABS: &[DetailsTab] = &[
    DetailsTab::Properties,
    DetailsTab::Schedule,
    DetailsTab::Relations,
    DetailsTab::Comments,
];

/// The tabs shown for an item in the item details.
const ITEM_TABS: &[DetailsTab] = &[
    DetailsTab::Properties,
    DetailsTab::Relations,
    DetailsTab::Learning,
    DetailsTab::Comments,
];

/// Returns the tabs to show for a document: the stack tabs for a stack, the item tabs otherwise.
fn tabs_of(doc: &Doc) -> &'static [DetailsTab] {
    if matches!(doc, Doc::Stack(_)) {
        STACK_TABS
    } else {
        ITEM_TABS
    }
}

/// Returns the label text of a details tab.
fn tab_label(tab: DetailsTab) -> &'static str {
    match tab {
        DetailsTab::Properties => "Properties",
        DetailsTab::Schedule => "Schedule",
        DetailsTab::Relations => "Relations",
        DetailsTab::Learning => "Learning",
        DetailsTab::Comments => "Comments",
    }
}

/// Draws the details tab bar, remembers the chosen tab and returns it, falling back to the first tab when the stored one is not shown.
fn tab_bar(e: &Editor, ui: &mut egui::Ui) -> DetailsTab {
    let tabs = tabs_of(&e.doc);
    let id = ui.make_persistent_id("item_details_tab");
    let stored = ui
        .data(|d| d.get_temp::<DetailsTab>(id))
        .unwrap_or_default();
    let current = if tabs.contains(&stored) {
        stored
    } else {
        tabs[0]
    };

    let mut chosen = current;
    // Wraps: four tabs are wider than a narrow details column, and a row that overflows widens the column (BUG-0056).
    ui.horizontal_wrapped(|ui| {
        for &tab in tabs {
            let selected = tab == current;
            let resp = ui.selectable_label(selected, tab_label(tab));
            resp.widget_info(|| WidgetInfo::labeled(Role::Tab, selected, tab_label(tab)));
            if resp.clicked() {
                chosen = tab;
                ui.data_mut(|d| d.insert_temp(id, tab));
            }
        }
    });
    chosen
}

/// A card of the notebook, tinted by the item's colour (STORY-0123).
pub(super) fn item_card<R>(
    e: &Editor,
    ui: &mut egui::Ui,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let p = crate::theme::palette_of(ui);
    let dark = ui.visuals().dark_mode;
    let colors = crate::item_look::card_colors(&p, dark, e.form.color.as_deref());
    kit::card_with(ui, colors, add)
}

/// The details view entry point for the item editor side column.
pub fn details(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    // The gradient band opens the details column (EPIC-073, STORY-0234); it is decoration only.
    gradient_panel::band(ui);
    kit::section(ui, "Details");
    choice_view::draw(e, ui);
    let current = tab_bar(e, ui);
    ui.add_space(8.0);
    match current {
        DetailsTab::Properties => tab_properties::draw(state, e, ui, out),
        DetailsTab::Schedule => tab_schedule::draw(state, e, ui, out),
        DetailsTab::Relations => tab_relations::draw(state, e, ui, out),
        DetailsTab::Learning => tab_learning::draw(state, e, ui),
        DetailsTab::Comments => tab_comments::draw(state, e, ui, out),
    }
}
