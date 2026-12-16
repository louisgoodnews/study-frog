//! A minimal tar (ustar) writer and reader, so a backup opens with any archive tool. Regular files
//! only; names of up to 255 bytes (split into prefix and name at a slash).

mod header;
mod read;
mod write;

pub use self::header::tar_header;
pub use self::read::{TarEntry, tar_copy, tar_next};
pub use self::write::{tar_bytes, tar_finish, tar_padding};
