//! The notification center: the bell's list as records the user can read, delete and filter, kept in the vault's
//! database so they survive a restart. Pure: the clock is `state.wall_ms`, storage is an effect.

use studyfrog_core::civil::{Date, days_between, format_date, utc_to_local};
use studyfrog_core::time::UnixMs;
use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};
pub use crate::notify_types::{
    MAX_AGE_MS, MAX_NOTIFICATIONS, Notification, NotifyEffect, NotifyFilter, NotifyMsg,
    NotifyTarget,
};
/// Opening a notification from the list.
mod open;
use open::open;

mod unread_count;
mod track;

pub use unread_count::*;
pub use track::*;
