//! Performing the calendar and board effects. Thin: the rules live in the service and domain crates.
use studyfrog_service::create::{IdSource, fresh_id_source};
use studyfrog_service::session::ServiceError;

mod board;
mod due;
mod reviews;
mod sessions;
mod timetable;

pub use board::{board_command, load_board};
pub use due::{peek_reminders, reminders};
pub use reviews::{move_reviews, review_plan, reviews_effect, undo_move};
pub use sessions::{delete, load_sessions, save, skip};
pub use timetable::{delete_timetable, read_timetable, save_timetable};

/// The message for an operation that needs a vault, when no vault is open.
const NO_VAULT: &str = "no vault is open";

/// Fresh ids seeded from the time `now_ns`, in nanoseconds since the Unix epoch.
fn ids(now_ns: i64) -> Result<IdSource, ServiceError> {
    fresh_id_source(u64::try_from(now_ns / 1_000_000).unwrap_or(0))
}
