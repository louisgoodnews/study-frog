//! Importing a file into the vault with the chosen policy, and reporting what was done.
use studyfrog_service::create::fresh_id_source;
use studyfrog_service::xfer_csv_map::CsvOptions;
use studyfrog_service::xfer_import::apply_import;

use super::read::read;
use crate::exec::Worker;
use crate::transfer_ui::Imported;

/// Read a file and import it into the vault with the chosen policy, returning what was done.
pub(super) fn import(
    w: &mut Worker,
    job: (
        &str,
        Option<&str>,
        studyfrog_service::xfer_plan::Policy,
        bool,
        &CsvOptions,
    ),
    now_ns: i64,
) -> Result<Box<Imported>, String> {
    let (path, target, policy, with_schedule, csv) = job;
    let (bundle, _, _) = read(path, csv)?;
    let session = w
        .session
        .as_mut()
        .ok_or_else(|| crate::view::help::tr("ui-exec-no-vault"))?;
    let ids = fresh_id_source(u64::try_from(now_ns / 1_000_000).unwrap_or(0))
        .map_err(|e| e.to_string())?;
    let done = apply_import(session, &bundle, target, (policy, with_schedule), ids)
        .map_err(|e| e.to_string())?;
    Ok(Box::new(Imported {
        created: done.created,
        replaced: done.replaced,
        skipped: done.skipped,
        notes: done.notes,
        info: done.info,
    }))
}
