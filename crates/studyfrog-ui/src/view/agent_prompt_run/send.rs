use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Pushes a prompt run message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: PromptRunMsg) {
    out.push(Msg::Prompts(PromptsMsg::Run(m)));
}

/// Returns the name of the prompt chosen for the run.
pub(in super::super) fn chosen(lang: &LangState, run: &PromptRun) -> String {
    PROMPTS
        .iter()
        .find(|p| Some(p.id) == run.prompt)
        .map_or_else(
            || label(lang, "ui-agent-prompt-choose").into_owned(),
            |p| prompt_of(p).title,
        )
}

/// Draws the prompt and model pickers of the prompt run.
pub(in super::super) fn pickers(
    lang: &LangState,
    run: &PromptRun,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ComboBox::from_label(label(lang, "ui-agent-prompt-label").into_owned())
        .selected_text(chosen(lang, run))
        .show_ui(ui, |ui| {
            let hint = label(lang, "ui-agent-prompt-choose-hint");
            for source in PROMPTS {
                let p = prompt_of(source);
                if ui
                    .selectable_label(run.prompt == Some(source.id), p.title)
                    .on_hover_text(hint.as_ref())
                    .clicked()
                {
                    send(out, PromptRunMsg::Choose(source.id));
                }
            }
        });
    let file_lbl = label(lang, "ui-agent-prompt-file-label");
    let file_hint = label(lang, "ui-agent-prompt-file-hint");
    if let Some(text) = text_field(ui, &file_lbl, &run.path, &file_hint, 1) {
        send(out, PromptRunMsg::Path(text));
    }
    ui.horizontal(|ui| {
        if ui
            .button(label(lang, "ui-agent-prompt-browse").into_owned())
            .on_hover_text(label(lang, "ui-agent-prompt-browse-hint").into_owned())
            .clicked()
        {
            send(out, PromptRunMsg::Browse);
        }
        if ui
            .add_enabled(
                !run.busy,
                egui::Button::new(label(lang, "ui-agent-prompt-prepare").into_owned()),
            )
            .on_hover_text(label(lang, "ui-agent-prompt-prepare-hint").into_owned())
            .clicked()
        {
            send(out, PromptRunMsg::Prepare);
        }
    });
}

/// Draws the review of the prompt run: the input, the chosen prompt and the answer.
pub(in super::super) fn review(
    state: &State,
    messages: &[studyfrog_agent::provider::Message],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    let name = state
        .agent
        .selected
        .clone()
        .unwrap_or_else(|| label(lang, "ui-agent-prompt-no-connection").into_owned());
    let chars: usize = messages.iter().map(|m| m.content.chars().count()).sum();
    let place_key = if local(state) {
        "ui-agent-prompt-place-local"
    } else {
        "ui-agent-prompt-place-remote"
    };
    let place = label(lang, place_key);
    let cut = state.prompt_run.file.as_ref().is_some_and(|f| f.2);
    let summary_key = if cut {
        "ui-agent-prompt-send-summary-cut"
    } else {
        "ui-agent-prompt-send-summary"
    };
    ui.label(label_args(
        lang,
        summary_key,
        &[
            ("name", &name),
            ("place", place.as_ref()),
            ("chars", &chars.to_string()),
        ],
    ));
    egui::CollapsingHeader::new(label(lang, "ui-agent-prompt-show-outgoing").into_owned())
        .id_salt("prompt-outgoing")
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(220.0)
                .show(ui, |ui| {
                    for m in messages {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&m.content)
                                    .monospace()
                                    .size(crate::typo::size(ui, crate::typo::Tier::Caption)),
                            )
                            .wrap(),
                        );
                    }
                });
        });
    ui.horizontal(|ui| {
        if ui
            .button(label(lang, "ui-agent-chat-send").into_owned())
            .on_hover_text(label(lang, "ui-agent-chat-send-hint").into_owned())
            .clicked()
        {
            send(out, PromptRunMsg::Send);
        }
        if ui
            .button(label(lang, "ui-agent-prompt-dont-send").into_owned())
            .on_hover_text(label(lang, "ui-agent-prompt-dont-send-hint").into_owned())
            .clicked()
        {
            send(out, PromptRunMsg::Cancel);
        }
    });
}
