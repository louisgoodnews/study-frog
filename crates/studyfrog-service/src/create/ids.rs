//! Fresh ids: the inputs for a new item's id (the time and random bytes), and the metadata it starts with.

use studyfrog_core::meta::Meta;
use studyfrog_core::time::UnixMs;
use studyfrog_md::ulid::compose_ulid;

use crate::session::ServiceError;

/// The inputs for a fresh id: the current time and 80 random bits. Supplied by the caller so the
/// use cases stay deterministic; see [`fresh_id_source`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdSource {
    /// Milliseconds since the Unix epoch.
    pub now_ms: u64,
    /// Random bytes.
    pub random: [u8; 10],
}

/// An id source from the clock and the operating system's random bytes (`getrandom`: the system RNG on
/// every platform, `/dev/urandom` is not there on Windows).
pub fn fresh_id_source(now_ms: u64) -> Result<IdSource, ServiceError> {
    let mut random = [0_u8; 10];
    getrandom::fill(&mut random)
        .map_err(|e| ServiceError::Io(format!("no randomness available: {e}")))?;
    Ok(IdSource { now_ms, random })
}

/// The metadata a new item starts with: its id, title, tags and creation time.
pub(crate) fn meta(title: &str, tags: &[String], ids: IdSource) -> Meta {
    Meta {
        uid: compose_ulid(ids.now_ms, ids.random),
        title: title.to_owned(),
        tags: tags.to_vec(),
        aliases: Vec::new(),
        created: Some(UnixMs(i64::try_from(ids.now_ms).unwrap_or(i64::MAX))),
        updated: None,
    }
}
