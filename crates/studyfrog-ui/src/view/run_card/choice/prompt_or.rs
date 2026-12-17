use super::*;

/// The prompt to draw: a pending choice item's prompt without its option list, else the item's own prompt.
pub(crate) fn prompt_or(
    run: &RunView,
    own: Vec<studyfrog_md::blocks::Block>,
) -> Vec<studyfrog_md::blocks::Block> {
    match pending_block(run) {
        Some((_, block)) => studyfrog_md::blocks::parse_blocks(&block.prompt),
        None => own,
    }
}

/// Number keys 1 to 9, option 1 to 9.
pub(in super::super) const NUMBER_KEYS: [Key; 9] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
];

/// The current item's choice block when the card shows its options: a typed item, awaiting the reveal
/// or already answered. An exam offers its options while the item awaits its submit, never after it:
/// an exam shows no answer until the end.
pub(crate) fn shown(run: &RunView) -> Option<(Uid, &ChoiceBlock)> {
    let exam = crate::exam_ui::is_exam(run);
    let offered = exam || is_item_typed(run);
    let open = awaiting_reveal(run) || (awaiting_rating(run) && !exam);
    if !offered || !open {
        return None;
    }
    pending_block(run)
}

/// Whether a choice item awaits its submit: the reveal is still open and the options are on screen.
pub(crate) fn pending(run: &RunView) -> bool {
    awaiting_reveal(run) && shown(run).is_some()
}

/// Number keys pick options and Enter submits, while a choice item awaits its submit.
pub(crate) fn keys(run: &RunView, ui: &egui::Ui, out: &mut Vec<Msg>) {
    let Some((uid, block)) = shown(run).filter(|_| pending(run)) else {
        return;
    };
    let len = block.options.len();
    let pressed = |k: Key| ui.input(|i| i.key_pressed(k));
    for (i, key) in NUMBER_KEYS.iter().enumerate().take(len) {
        if pressed(*key) {
            out.push(Msg::Rehearsal(MsgRehearsal::Choice(ChoiceMsg::Pick(i))));
        }
    }
    let ready = can_submit(&picked_for(&run.choice, uid, len));
    if ready && pressed(Key::Enter) {
        out.push(Msg::Rehearsal(MsgRehearsal::Choice(ChoiceMsg::Submit)));
    }
}

/// The options of the current choice item: picks before the answer, the marks after it.
pub(crate) fn options(
    run: &RunView,
    uid: Uid,
    block: &ChoiceBlock,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let _timer = studyfrog_debugging::timed("choice", "draw options");
    let picked = picked_for(&run.choice, uid, block.options.len());
    if awaiting_rating(run) {
        answered(block, &picked, ui);
    } else if crate::exam_ui::is_exam(run) {
        answering(
            block,
            &picked,
            (
                "Submit and lock answer",
                "Submits your choice and locks it.",
            ),
            ui,
            out,
        );
    } else {
        answering(
            block,
            &picked,
            (
                "Submit answer",
                "Checks the chosen options against the card (Enter).",
            ),
            ui,
            out,
        );
    }
}
