//! The size of the Create dialog and the buttons at the top right and the grip at the lower left that change it.

use eframe::egui::{self, Align, Context, Id, Layout, Role, Sense, WidgetInfo, vec2};
use studyfrog_service::create_more::NewKind;
use crate::modal::{CreateForm, ModalMsg};
use crate::msg::Msg;
use crate::view::icons::{Glyph, icon_button};

mod normal;
mod discard_question;

pub use normal::*;
pub(super) use discard_question::*;
