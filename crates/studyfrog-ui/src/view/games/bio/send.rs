use super::*;
use crate::model::ui_language::LangState;
use crate::view::games::{lang_text as lt, lang_text_args as lta};

/// Pushes a bio message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: BioMsg) {
    out.push(Msg::Bio(m));
}

/// Draw the non-blocking mid-run / post-run bio check-in card (`STORY-0253`).
pub fn draw_bio_checkin(state: &State, is_mid_run: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if state.bio.dismissed {
        return;
    }
    let allowed = match state.bio.timing {
        BioPromptTiming::Off => false,
        BioPromptTiming::MidRun => is_mid_run,
        BioPromptTiming::PostRun => !is_mid_run,
        BioPromptTiming::Both => true,
    };
    if !allowed {
        return;
    }
    let p = palette_of(ui);
    let lang = &state.lang;
    let now_ms = state.home.as_ref().map_or(0, |h| h.now_ms);
    let events = state
        .bio
        .snapshot
        .as_ref()
        .map(|s| s.events.as_slice())
        .unwrap_or(&[]);
    let need_drink =
        now_ms == 0 || should_prompt_kind(events, BioKind::Drink, now_ms, 2 * 3_600_000);
    let need_eat = now_ms == 0 || should_prompt_kind(events, BioKind::Eat, now_ms, 4 * 3_600_000);
    let need_sleep =
        now_ms == 0 || should_prompt_kind(events, BioKind::Sleep, now_ms, 12 * 3_600_000);
    if !need_drink && !need_eat && !need_sleep {
        return;
    }

    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(text(ui, lt(lang, "games-bio-checkin-heading"), Tier::Heading).strong());
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                if kit::quiet_button(ui, &lt(lang, "games-bio-skip"))
                    .on_hover_text(lt(lang, "games-bio-skip-hint"))
                    .clicked()
                {
                    send(out, BioMsg::DismissPrompt);
                }
            });
        });
        ui.label(RichText::new(lt(lang, "games-bio-checkin-note")).color(p.text_weak));
        ui.add_space(4.0);
        if need_drink {
            quick_row(
                lang,
                &lt(lang, "games-bio-drank"),
                BioKind::Drink,
                None,
                ui,
                out,
            );
        }
        if need_eat {
            quick_row(
                lang,
                &lt(lang, "games-bio-ate"),
                BioKind::Eat,
                None,
                ui,
                out,
            );
        }
        if need_sleep {
            quick_row(
                lang,
                &lt(lang, "games-bio-slept"),
                BioKind::Sleep,
                Some(420),
                ui,
                out,
            );
        }
    });
    ui.add_space(6.0);
}

/// Draws a row of quick-log buttons for one kind of entry, each logging it as happening just now, 30 minutes, an hour or two hours ago.
pub(in super::super) fn quick_row(
    lang: &LangState,
    prefix: &str,
    kind: BioKind,
    duration_min: Option<u32>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(prefix);
        for (ago, chip_key) in [
            (0, "games-bio-ago-now"),
            (30, "games-bio-ago-30m"),
            (60, "games-bio-ago-1h"),
            (120, "games-bio-ago-2h"),
        ] {
            let chip = lt(lang, chip_key);
            let tip = lta(
                lang,
                "games-bio-quick-hint",
                &[("prefix", prefix), ("chip", &chip)],
            );
            if kit::quiet_button(ui, &format!("{prefix}: {chip}"))
                .on_hover_text(tip)
                .clicked()
            {
                send(
                    out,
                    BioMsg::LogQuick {
                        kind,
                        ago_minutes: ago,
                        duration_min,
                        label: Some(prefix.to_owned()),
                    },
                );
            }
        }
    });
}
