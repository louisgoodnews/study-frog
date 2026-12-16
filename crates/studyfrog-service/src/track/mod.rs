//! What a new item leaves behind: a card on the board and, for a stack with a due date, a deadline
//! on the calendar. Best effort by design: the item itself already exists, so a failure here is
//! reported to the caller rather than undoing the file.

mod board;
mod cards;
mod due;
mod links;
mod tracked;

pub use self::board::add_to_board;
pub use self::cards::{MAX_BOARD_CARDS_PER_IMPORT, create_card_tracked, track_cards};
pub use self::due::{DEFAULT_DUE_MINUTE, DueDate, add_deadline};
pub use self::tracked::{Tracked, create_tracked};
