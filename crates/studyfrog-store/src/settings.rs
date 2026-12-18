//! Read-only queries over stack settings and today's activity.

use std::collections::HashMap;

use rusqlite::Connection;
use studyfrog_core::scheduler::{Scheduler, scheduler_from_name};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::parse_ulid;

use crate::error::{StoreError, sql_err};

pub use crate::settings_daily::{DailyCounts, daily_counts};

/// The stack an item belongs to and that stack's scheduling settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemHome {
    /// The owning stack.
    pub stack: Uid,
    /// The stack's scheduler, `None` for the vault default.
    pub scheduler: Option<Scheduler>,
    /// The stack's retention override.
    pub request_retention: Option<f32>,
    /// The stack's switch for familiarity, `None` for the vault default.
    pub familiarity: Option<bool>,
}

/// Daily allowances of a stack; `None` means unlimited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackLimits {
    /// New items per day.
    pub new_items: Option<u32>,
    /// Reviews per day.
    pub reviews: Option<u32>,
}

/// Parses a stored ULID text into an id, failing with a corruption error when it is not one.
pub(crate) fn uid_of(text: &str) -> Result<Uid, StoreError> {
    parse_ulid(text).ok_or_else(|| StoreError::Corrupt(format!("ulid: {text:?}")))
}

/// The scheduler named in a stored setting, or None when no scheduler is set.
fn scheduler_of(name: Option<String>) -> Result<Option<Scheduler>, StoreError> {
    name.map(|n| {
        scheduler_from_name(&n).ok_or_else(|| StoreError::Corrupt(format!("scheduler: {n:?}")))
    })
    .transpose()
}

/// Home of every indexed item that sits in a stack (items in the inbox are absent).
pub fn item_homes(conn: &Connection) -> Result<HashMap<Uid, ItemHome>, StoreError> {
    let sql = "SELECT i.uid, s.uid, s.scheduler, s.request_retention, s.familiarity
               FROM item i JOIN stack_setting s ON s.folder = i.stack_path";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<f32>>(3)?,
                r.get::<_, Option<bool>>(4)?,
            ))
        })
        .map_err(sql_err)?;
    let mut homes = HashMap::new();
    for row in rows {
        let (item, stack, scheduler, retention, familiarity) = row.map_err(sql_err)?;
        homes.insert(
            uid_of(&item)?,
            ItemHome {
                stack: uid_of(&stack)?,
                scheduler: scheduler_of(scheduler)?,
                request_retention: retention,
                familiarity,
            },
        );
    }
    Ok(homes)
}

/// Daily limits of every stack that sets any.
pub fn stack_limits(conn: &Connection) -> Result<HashMap<Uid, StackLimits>, StoreError> {
    let sql = "SELECT uid, daily_new_limit, daily_review_limit FROM stack_setting
               WHERE daily_new_limit IS NOT NULL OR daily_review_limit IS NOT NULL";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Option<u32>>(1)?,
                r.get::<_, Option<u32>>(2)?,
            ))
        })
        .map_err(sql_err)?;
    let mut limits = HashMap::new();
    for row in rows {
        let (stack, new_items, reviews) = row.map_err(sql_err)?;
        limits.insert(uid_of(&stack)?, StackLimits { new_items, reviews });
    }
    Ok(limits)
}

/// A row of `stack_setting`: the stack, its scheduler name, retention override and familiarity switch.
pub(crate) type ItemHomeRow = (String, Option<String>, Option<f32>, Option<bool>);

/// Converts an item's raw home row into its home: stack, scheduler, retention and familiarity.
pub(crate) fn home_of_row(
    (stack, scheduler, request_retention, familiarity): ItemHomeRow,
) -> Result<ItemHome, StoreError> {
    Ok(ItemHome {
        stack: uid_of(&stack)?,
        scheduler: scheduler_of(scheduler)?,
        request_retention,
        familiarity,
    })
}

/// Home of one item, if it sits in a stack. A single indexed lookup, cheap enough per rating.
pub fn item_home(conn: &Connection, item: Uid) -> Result<Option<ItemHome>, StoreError> {
    let sql = "SELECT s.uid, s.scheduler, s.request_retention, s.familiarity
               FROM item i JOIN stack_setting s ON s.folder = i.stack_path WHERE i.uid = ?1";
    let found = conn.query_row(sql, [studyfrog_md::ulid::format_ulid(item)], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
    });
    match found {
        Ok(row) => home_of_row(row).map(Some),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(sql_err(e)),
    }
}
