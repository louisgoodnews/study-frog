//! The scheduled and event-bound jobs of `scripts.toml`, for the app's job editor (STORY-0151): each job with the time
//! it next runs, the file written back after a check, the job's history in the app log, and the scripts that can be
//! run by hand. The clock is passed in; the file is read and written here.

mod file;
mod history;
mod next;
mod row;
mod serialize;

pub use file::{read_config, save, scripts_available};
pub use history::history;
pub use next::{format_when, next_run};
pub use row::{JobRow, rows_of};
pub use serialize::to_text;
