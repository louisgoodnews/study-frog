//! The page of a stack: breadcrumb, title, status and actions on top, then its tabs.
use crate::msg::MsgBrowse;

mod more;
use self::more::more_actions;
use eframe::egui::{self, Key, RichText};
use studyfrog_store::overview::StackRow;

use crate::home_ui::HomeMsg;
use crate::library_ui::LibraryMsg;
use crate::modal::ModalMsg;
use crate::msg::Msg;
use crate::stack_view_ui::{StackTab, StackViewMsg, TABS, tab_of};
use crate::state::{Selection, State};
use crate::theme::palette_of;
use crate::theme::style::style_of;
use crate::view::status_ui::status_menu;

mod header;
mod tab;
mod tabbar;

use self::header::{actions, breadcrumb, headline};
pub use self::tab::draw;
use self::tabbar::{send, tab_bar};
