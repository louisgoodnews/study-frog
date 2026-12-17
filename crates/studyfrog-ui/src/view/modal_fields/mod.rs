//! The parent-stack picker and the due-date fields of the Create dialog.

use eframe::egui::{self, ComboBox, Role, WidgetInfo};
use studyfrog_service::create_more::NewKind;
use crate::modal::{CreateForm, Field, ModalMsg, stack_labels};
use crate::msg::Msg;
use crate::session_form::REMINDER_CHOICES;
use crate::state::State;
use crate::view::date_picker::{date_field, today_of};

mod send;
mod priority_choice;

pub(super) use send::*;
pub(super) use priority_choice::*;
