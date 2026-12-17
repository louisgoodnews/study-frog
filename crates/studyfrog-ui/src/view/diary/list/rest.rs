use super::*;

/// Draws the diary filter controls: the search field and the stack filter drop-down.
pub(in crate::view::diary::list) fn filter_controls(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        let mut search = state.diary.search_query.clone();
        let search_field = ui.add(
            TextEdit::singleline(&mut search)
                .hint_text("Search reflections or tags...")
                .desired_width(220.0),
        );
        search_field.widget_info(|| {
            WidgetInfo::labeled(Role::TextInput, true, "Search reflections or tags")
        });
        if search != state.diary.search_query {
            diary_msg(out, DiaryMsg::SetSearch(search));
        }

        ui.add_space(8.0);
        ui.label("Stack:");
        let current_stack = state.diary.filter_stack.as_deref().unwrap_or("All");
        let stack_combo = egui::ComboBox::from_id_salt("diary-stack-filter")
            .selected_text(current_stack)
            .show_ui(ui, |ui| {
                let all_btn = ui
                    .selectable_label(state.diary.filter_stack.is_none(), "All")
                    .on_hover_text("Shows the entries of every stack.");
                all_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "All stacks"));
                if all_btn.clicked() {
                    diary_msg(out, DiaryMsg::SetFilterStack(None));
                }
                if let Some(vault) = &state.vault {
                    for s in &vault.overview.stacks {
                        let sel = state.diary.filter_stack.as_deref() == Some(&s.folder);
                        let tip = format!("Shows the entries of {}.", s.title);
                        let opt = ui.selectable_label(sel, &s.title).on_hover_text(tip);
                        opt.widget_info(|| {
                            WidgetInfo::labeled(
                                Role::Button,
                                true,
                                format!("Filter by {}", s.title),
                            )
                        });
                        if opt.clicked() {
                            diary_msg(out, DiaryMsg::SetFilterStack(Some(s.folder.clone())));
                        }
                    }
                }
            });
        stack_combo
            .response
            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Filter by stack"));

        ui.add_space(8.0);
        ui.label("Rating:");
        let scale_text = state
            .diary
            .filter_rating_scale
            .as_deref()
            .unwrap_or("Any scale");
        let scale_combo = egui::ComboBox::from_id_salt("diary-scale-filter")
            .selected_text(scale_text)
            .show_ui(ui, |ui| {
                let any_btn = ui
                    .selectable_label(state.diary.filter_rating_scale.is_none(), "Any scale")
                    .on_hover_text("Shows the entries with any rating scale.");
                any_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Any scale"));
                if any_btn.clicked() {
                    diary_msg(out, DiaryMsg::SetFilterRating(None, None));
                }
                for &scale in &STANDARD_SCALES {
                    let sel = state.diary.filter_rating_scale.as_deref() == Some(scale);
                    let tip = format!("Shows the entries rated on {scale}.");
                    let opt = ui.selectable_label(sel, scale).on_hover_text(tip);
                    opt.widget_info(|| {
                        WidgetInfo::labeled(Role::Button, true, format!("Filter scale {scale}"))
                    });
                    if opt.clicked() {
                        let min_r = state.diary.filter_min_rating.unwrap_or(3);
                        diary_msg(
                            out,
                            DiaryMsg::SetFilterRating(Some(scale.to_owned()), Some(min_r)),
                        );
                    }
                }
            });
        scale_combo
            .response
            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Filter by rating scale"));

        if state.diary.filter_rating_scale.is_some() {
            ui.add_space(4.0);
            ui.label("Min score:");
            for score in 1..=5 {
                let sel = state.diary.filter_min_rating == Some(score);
                let tip = format!("Shows the entries scoring {score} or more.");
                let btn = ui
                    .selectable_label(sel, format!("{score}+"))
                    .on_hover_text(tip);
                btn.widget_info(|| {
                    WidgetInfo::labeled(Role::Button, true, format!("Minimum score of {score}"))
                });
                if btn.clicked() {
                    let scale = state.diary.filter_rating_scale.clone();
                    diary_msg(out, DiaryMsg::SetFilterRating(scale, Some(score)));
                }
            }
        }
    });
}
