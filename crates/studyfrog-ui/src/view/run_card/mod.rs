//! The inside of the rehearsal card: the prompt, the answer, the marks and the rating buttons.
use crate::msg::MsgRehearsal;

pub(crate) mod choice;
mod parts;
mod typed;
use self::parts::{
    case_controls, case_result, last_time_line, mark_row, reveal_controls, source_link,
};
use self::typed::is_item_typed;
use eframe::egui::{self, Button, Color32, FontId, Key, RichText, Sense, Stroke, TextStyle, vec2};
use studyfrog_core::event::Difficulty;
use studyfrog_core::review::Rating;
use studyfrog_md::blocks::Block;
use studyfrog_rehearsal::input::Action;
use studyfrog_rehearsal::session::current_item;

use crate::msg::Msg;
use crate::run_state::{ItemContent, RunView, blocks_of};
use crate::run_update::{awaiting_rating, awaiting_reveal};
use crate::theme::{palette_of, tint};
use crate::view::widgets::text_field;
use crate::view::{kit, preview::draw_blocks};

mod body;
mod controls;
pub(crate) mod hint;

pub(crate) use self::body::item_scroll;
pub(crate) use self::controls::{MARKS, RATINGS, paused};
use self::controls::{act, rating_buttons, score_line};
