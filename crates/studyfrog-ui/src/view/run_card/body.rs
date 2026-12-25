//! The item's text of the rehearsal card: its scrolling area, the prompt, the answer and the item's layout.

use super::*;

/// The room below the item's area kept in the visible card for the reveal or rating buttons (the row above the
/// rating buttons is counted by `rating_row_height`). The area itself shrinks to a short item.
const ITEM_BELOW: f32 = 60.0;

/// The least height of the item's area, however small the window.
const ITEM_MIN: f32 = 40.0;

/// Markdown blocks at a larger size, optionally in one colour.
fn markdown(
    ui: &mut egui::Ui,
    blocks: &[Block],
    size: f32,
    color: Option<Color32>,
    out: &mut Vec<Msg>,
) {
    ui.scope(|ui| {
        ui.set_max_width(ui.available_width());
        ui.data_mut(|d| d.insert_temp(egui::Id::NULL, crate::view::preview::WideProse));
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        ui.style_mut()
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(size));
        ui.visuals_mut().override_text_color = color;
        draw_blocks(ui, blocks, out);
        ui.data_mut(|d| d.remove::<crate::view::preview::WideProse>(egui::Id::NULL));
    });
}

/// The line above each rating button, every column reserving it, so the buttons stay level.
fn rating_row_height(ui: &egui::Ui) -> f32 {
    ui.text_style_height(&TextStyle::Body) + ui.spacing().item_spacing.y
}

/// The item's text, in an area of its own that scrolls, so a long item never pushes the rating buttons off
/// the screen; the buttons follow the area.
pub(crate) fn item_scroll(
    run: &RunView,
    lang: &crate::model::ui_language::LangState,
    ready: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    // The room left in the visible card (a speech notice above the item takes some of it), less what must
    // stay in view below the item's area.
    let fixed = ITEM_BELOW + rating_row_height(ui);
    let bottom = ui.clip_rect().bottom();
    let height = (bottom - ui.cursor().top() - fixed).max(ITEM_MIN);
    let rating = egui::ScrollArea::vertical()
        .id_salt("rehearsal-item-scroll")
        .max_height(height)
        // Shrinks to a short item, so its answer field and buttons sit right under it.
        .auto_shrink([false, true])
        .show(ui, |ui| item(run, lang, ready, ui, out))
        .inner;
    if rating {
        rating_buttons(run, lang, ui, out);
    } else if awaiting_reveal(run) && !crate::exam_ui::is_exam(run) {
        ui.add_space(8.0);
        ui.vertical_centered(|ui| parts::reveal_buttons(run, lang, ui, out));
    }
}

/// Draws the item's text and marks. Returns whether the rating buttons follow it.
pub(crate) fn item(
    run: &RunView,
    lang: &crate::model::ui_language::LangState,
    ready: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) -> bool {
    let Some((uid, content)) =
        current_item(&run.session).and_then(|uid| run.content.get(&uid).map(|c| (uid, c)))
    else {
        ui.add_space(24.0);
        ui.label(crate::view::help::tr_lang(lang, "ui-misc-run-loading"));
        return false;
    };
    ui.add_space(6.0);
    let (prompt, answer) = run
        .blocks
        .get(&uid)
        .cloned()
        .unwrap_or_else(|| blocks_of(content));
    let heading = crate::typo::size(ui, crate::typo::Tier::Heading);
    // A choice item shows its prompt above the options, never the option list as Markdown: that would tick
    // the correct box in an exam, which shows no answer until the end.
    let on_screen = choice::shown(run);
    let prompt = choice::prompt_or(run, prompt);
    markdown(ui, &prompt, heading, None, out);
    if hint::offered(run) {
        hint::collapsible(run, lang, ui, out);
        ui.add_space(6.0);
    }
    crate::speech_choice::read_view::draw(run, content, ui, out);
    if let Some(v) = &content.occlusion {
        let shown = awaiting_rating(run) && !crate::exam_ui::is_exam(run);
        crate::view::occlusion_paint::run_picture(ui, v, shown);
    }
    source_link(content, ui, out);
    ui.add_space(8.0);
    let exam = crate::exam_ui::is_exam(run);
    if let (true, Some(case)) = (exam, content.case.as_deref()) {
        crate::view::exam_card::case_question(run, case, ui, out);
    }
    if let Some((uid, block)) = on_screen {
        choice::options(run, uid, block, ui, out);
        ui.add_space(8.0);
    }
    if exam {
        crate::view::exam_card::controls(run, on_screen.is_some(), ui, out);
        return false;
    }
    mark_row(run, lang, ui, out);
    ui.add_space(12.0);
    if awaiting_reveal(run) {
        if let Some(case) = content.case.as_deref() {
            case_controls(run, case, ui, out);
        }
        reveal_controls(run, lang, ready, ui, out);
    } else if awaiting_rating(run) {
        ui.separator();
        ui.add_space(6.0);
        // The answer is body text in the text colour (APCA body target), set apart by the rule above it.
        let body = crate::typo::body_size(ui);
        markdown(ui, &answer, body, None, out);
        if content.case.is_some() {
            ui.add_space(8.0);
            case_result(run, ui);
        }
        if let Some(scored) = &run.scored {
            ui.add_space(8.0);
            score_line(scored, ui);
        }
        ui.add_space(14.0);
        return true;
    }
    false
}
