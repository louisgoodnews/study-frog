use super::*;
use crate::model::ui_language::{label, label_args};

/// Draws the diary filter controls: the search field and the stack filter drop-down.
pub(in super::super) fn filter_controls(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.horizontal_wrapped(|ui| {
        let mut search = state.diary.search_query.clone();
        let search_field = ui.add(
            TextEdit::singleline(&mut search)
                .hint_text(label(lang, "diary-filter-search-hint"))
                .desired_width(220.0),
        );
        let search_a11y = label(lang, "diary-filter-search-a11y");
        search_field
            .widget_info(|| WidgetInfo::labeled(Role::TextInput, true, search_a11y.as_ref()));
        if search != state.diary.search_query {
            diary_msg(out, DiaryMsg::SetSearch(search));
        }

        ui.add_space(8.0);
        ui.label(label(lang, "diary-filter-stack-label"));
        let all_stacks = label(lang, "diary-filter-stack-all");
        let current_stack = state
            .diary
            .filter_stack
            .as_deref()
            .unwrap_or(all_stacks.as_ref());
        let stack_combo = egui::ComboBox::from_id_salt("diary-stack-filter")
            .selected_text(current_stack)
            .show_ui(ui, |ui| {
                let all_btn = ui
                    .selectable_label(state.diary.filter_stack.is_none(), all_stacks.as_ref())
                    .on_hover_text(label(lang, "diary-filter-stack-all-hint"));
                let all_a11y = label(lang, "diary-filter-stack-all-a11y");
                all_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, all_a11y.as_ref()));
                if all_btn.clicked() {
                    diary_msg(out, DiaryMsg::SetFilterStack(None));
                }
                if let Some(vault) = &state.vault {
                    for s in &vault.overview.stacks {
                        let sel = state.diary.filter_stack.as_deref() == Some(&s.folder);
                        let tip = label_args(
                            lang,
                            "diary-filter-stack-item-hint",
                            &[("title", &s.title)],
                        );
                        let opt = ui.selectable_label(sel, &s.title).on_hover_text(tip);
                        let opt_a11y = label_args(
                            lang,
                            "diary-filter-stack-item-a11y",
                            &[("title", &s.title)],
                        );
                        opt.widget_info(|| WidgetInfo::labeled(Role::Button, true, &opt_a11y));
                        if opt.clicked() {
                            diary_msg(out, DiaryMsg::SetFilterStack(Some(s.folder.clone())));
                        }
                    }
                }
            });
        let stack_a11y = label(lang, "diary-filter-stack-a11y");
        stack_combo
            .response
            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, stack_a11y.as_ref()));

        ui.add_space(8.0);
        ui.label(label(lang, "diary-filter-rating-label"));
        let any_scale = label(lang, "diary-filter-scale-any");
        let scale_text = state
            .diary
            .filter_rating_scale
            .as_deref()
            .unwrap_or(any_scale.as_ref());
        let scale_combo = egui::ComboBox::from_id_salt("diary-scale-filter")
            .selected_text(scale_text)
            .show_ui(ui, |ui| {
                let any_btn = ui
                    .selectable_label(
                        state.diary.filter_rating_scale.is_none(),
                        any_scale.as_ref(),
                    )
                    .on_hover_text(label(lang, "diary-filter-scale-any-hint"));
                any_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, any_scale.as_ref()));
                if any_btn.clicked() {
                    diary_msg(out, DiaryMsg::SetFilterRating(None, None));
                }
                for &scale in &STANDARD_SCALES {
                    let sel = state.diary.filter_rating_scale.as_deref() == Some(scale);
                    let tip = label_args(lang, "diary-filter-scale-item-hint", &[("scale", scale)]);
                    let opt = ui.selectable_label(sel, scale).on_hover_text(tip);
                    let opt_a11y =
                        label_args(lang, "diary-filter-scale-item-a11y", &[("scale", scale)]);
                    opt.widget_info(|| WidgetInfo::labeled(Role::Button, true, &opt_a11y));
                    if opt.clicked() {
                        let min_r = state.diary.filter_min_rating.unwrap_or(3);
                        diary_msg(
                            out,
                            DiaryMsg::SetFilterRating(Some(scale.to_owned()), Some(min_r)),
                        );
                    }
                }
            });
        let scale_a11y = label(lang, "diary-filter-scale-a11y");
        scale_combo
            .response
            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, scale_a11y.as_ref()));

        if state.diary.filter_rating_scale.is_some() {
            ui.add_space(4.0);
            ui.label(label(lang, "diary-filter-min-score-label"));
            for score in 1..=5 {
                let sel = state.diary.filter_min_rating == Some(score);
                let score_str = score.to_string();
                let tip = label_args(
                    lang,
                    "diary-filter-min-score-hint",
                    &[("score", &score_str)],
                );
                let btn = ui
                    .selectable_label(sel, format!("{score}+"))
                    .on_hover_text(tip);
                let btn_a11y = label_args(
                    lang,
                    "diary-filter-min-score-a11y",
                    &[("score", &score_str)],
                );
                btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, &btn_a11y));
                if btn.clicked() {
                    let scale = state.diary.filter_rating_scale.clone();
                    diary_msg(out, DiaryMsg::SetFilterRating(scale, Some(score)));
                }
            }
        }
    });
}
