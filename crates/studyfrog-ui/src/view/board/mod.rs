//! The kanban board: columns side by side with WIP counts, draggable cards, and button
//! alternatives to every drag so the board works from the keyboard and with a screen reader.

mod card_parts;
use self::card_parts::{card_buttons, card_editor};
use eframe::egui::{self, CornerRadius, Frame, Id, Margin, RichText, Stroke};
use studyfrog_board::model::{Card, Column, over_limit};
use studyfrog_core::uid::Uid;
use crate::kanban::{BoardMsg, CardEdit};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::theme::style::CARD_RADIUS;
use crate::view::widgets::text_field;
use crate::view::{gradient_panel, home_hero, kit};

mod min_column_height;
mod column;

pub use min_column_height::*;
pub(super) use column::*;
