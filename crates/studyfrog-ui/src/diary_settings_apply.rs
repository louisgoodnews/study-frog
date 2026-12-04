//! Diary messages that change the draft of the entry being written, the custom scales and the home hint, in place.

use crate::diary_msg::DiaryMsg;
use crate::state::State;

/// The draft of the entry being written, the custom scales and the home hint.
pub(crate) fn apply_settings(state: &mut State, msg: DiaryMsg) {
    match msg {
        DiaryMsg::UpdateDraftTitle(t) => {
            if let Some(draft) = &mut state.diary.active_entry {
                draft.title = t;
                draft.is_dirty = true;
            }
        }
        DiaryMsg::UpdateDraftMinutes(m) => {
            if let Some(draft) = &mut state.diary.active_entry {
                draft.study_minutes = m;
                draft.is_dirty = true;
            }
        }
        DiaryMsg::UpdateDraftRating(scale, val) => {
            if let Some(draft) = &mut state.diary.active_entry {
                match val {
                    Some(v) => {
                        draft.ratings.insert(scale, v);
                    }
                    None => {
                        draft.ratings.remove(&scale);
                    }
                }
                draft.is_dirty = true;
            }
        }
        DiaryMsg::UpdateDraftStacks(s) => {
            if let Some(draft) = &mut state.diary.active_entry {
                draft.stacks = s;
                draft.is_dirty = true;
            }
        }
        DiaryMsg::UpdateDraftTags(t) => {
            if let Some(draft) = &mut state.diary.active_entry {
                draft.tags = t;
                draft.is_dirty = true;
            }
        }
        DiaryMsg::UpdateDraftContent(c) => {
            if let Some(draft) = &mut state.diary.active_entry {
                draft.content = c;
                draft.is_dirty = true;
            }
        }
        DiaryMsg::ToggleScaleVisibility(scale, visible) => {
            if visible {
                if !state.diary.settings.visible_scales.contains(&scale) {
                    state.diary.settings.visible_scales.push(scale);
                }
            } else {
                state
                    .diary
                    .settings
                    .visible_scales
                    .retain(|s| s.as_str() != scale);
            }
        }
        DiaryMsg::AddCustomScale(def) => {
            state
                .diary
                .settings
                .custom_scales
                .retain(|s| s.id != def.id);
            state.diary.settings.custom_scales.push(def);
            state.diary.custom_scale_draft = None;
        }
        DiaryMsg::RemoveCustomScale(id) => {
            state.diary.settings.custom_scales.retain(|s| s.id != id);
        }
        DiaryMsg::SetShowHomeHint(show) => {
            state.diary.settings.show_home_hint = show;
        }
        DiaryMsg::UpdateCustomDraft(draft) => {
            state.diary.custom_scale_draft = draft;
        }
        _ => unreachable!("apply sends only the diary messages handled here"),
    }
}
