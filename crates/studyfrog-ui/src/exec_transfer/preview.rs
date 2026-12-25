//! Planning an import for the preview the user sees before anything is written.
use studyfrog_service::xfer_csv_map::{CsvOptions, problem_text};
use studyfrog_service::xfer_plan::{counts, plan_import};

use super::read::read;
use crate::exec::Worker;
use crate::transfer_ui::Preview;

/// How many planned lines a preview shows, so a large import stays light.
const SHOWN_LINES: usize = 100;

/// Read a file and plan its import into the vault, for the preview the user sees before importing.
pub(super) fn preview(
    w: &Worker,
    path: &str,
    (target, csv): (Option<&str>, &CsvOptions),
) -> Result<Box<Preview>, String> {
    let session = w
        .session
        .as_ref()
        .ok_or_else(|| crate::view::help::tr("ui-exec-no-vault"))?;
    let (bundle, adapter, csv) = read(path, csv)?;
    let plan = plan_import(session, &bundle, target).map_err(|e| e.to_string())?;
    Ok(Box::new(Preview {
        adapter,
        total: plan.lines.len(),
        counts: counts(&plan),
        new_stacks: plan.new_stacks,
        warnings: plan
            .warnings
            .iter()
            .filter(|w| {
                !csv.as_ref()
                    .is_some_and(|c| c.problems.iter().any(|p| problem_text(p) == **w))
            })
            .cloned()
            .collect(),
        scheduling: bundle.scheduling && bundle.items.iter().any(|i| !i.reviews.is_empty()),
        files: bundle.files.len(),
        lines: plan.lines.into_iter().take(SHOWN_LINES).collect(),
        csv,
    }))
}
