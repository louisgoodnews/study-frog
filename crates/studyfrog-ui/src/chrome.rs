//! The window chrome: the sidebar, the top-bar menus, the global search and the notification list.
//! Pure: no egui, no I/O.
mod dispatch;
mod label;
mod search;
mod types;

pub mod focus;

pub use crate::notify::MAX_NOTIFICATIONS;
pub use dispatch::{unread, update};
pub use label::{MAX_VAULT_NAME, vault_label};
pub use search::MAX_RESULTS;
pub use types::{Chrome, ChromeMsg, Menu};
