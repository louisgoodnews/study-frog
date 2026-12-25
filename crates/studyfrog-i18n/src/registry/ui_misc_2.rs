//! The `ui-misc` entries of the key registry, part 2 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-misc` area (part 2).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-misc-jobs-schedule-hint",
        "0 9 * * mon-fri, @daily or empty",
        "ui-misc",
    ),
    entry("ui-misc-jobs-events", "Starts on these events:", "ui-misc"),
    entry(
        "ui-misc-jobs-timeout-access",
        "Timeout { $secs } s, access { $access }.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-recent", "Recent runs:", "ui-misc"),
    entry(
        "ui-misc-jobs-no-runs",
        "No runs in the app log yet.",
        "ui-misc",
    ),
    entry(
        "ui-misc-jobs-adhoc-title",
        "Run a script by hand",
        "ui-misc",
    ),
    entry(
        "ui-misc-jobs-no-scripts",
        "No scripts in the scripts folder yet.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-choose-script", "choose a script", "ui-misc"),
    entry("ui-misc-jobs-args-hint", "arguments", "ui-misc"),
    entry("ui-misc-jobs-adhoc-run", "Run", "ui-misc"),
    entry(
        "ui-misc-jobs-adhoc-run-hint",
        "Runs the chosen script once with these arguments, as a typed script run in the Console.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-new-title", "New job", "ui-misc"),
    entry(
        "ui-misc-jobs-put-script",
        "Put a script in the scripts folder first.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-new-name-hint", "job name", "ui-misc"),
    entry("ui-misc-jobs-add", "Add job", "ui-misc"),
    entry(
        "ui-misc-jobs-add-hint",
        "Adds a job for this script, switched on, with no schedule or events yet; set those, then save.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-title", "Scheduled jobs", "ui-misc"),
    entry("ui-misc-close", "Close", "ui-misc"),
    entry(
        "ui-misc-jobs-close-hint",
        "Closes the job editor. Saved changes stay saved.",
        "ui-misc",
    ),
    entry(
        "ui-misc-jobs-subtitle",
        "Jobs run on their schedule or when their event happens, from the app's scripts folder. They run only while StudyFrog runs.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-not-used", "Not used: { $error }", "ui-misc"),
    entry(
        "ui-misc-jobs-empty",
        "No jobs yet. Add them to scripts.toml in the scripts folder.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-status-off", "off", "ui-misc"),
    entry("ui-misc-jobs-status-event", "on event", "ui-misc"),
    entry("ui-misc-jobs-status-schedule", "on schedule", "ui-misc"),
    entry("ui-misc-jobs-status-manual", "by hand", "ui-misc"),
    entry(
        "ui-misc-jobs-select-hint",
        "Shows this job's details.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-no-next", "no next run", "ui-misc"),
    entry("ui-misc-jobs-next", "next: { $next }", "ui-misc"),
    entry("ui-misc-jobs-run-now", "Run now", "ui-misc"),
    entry(
        "ui-misc-jobs-run-now-hint",
        "Runs this job now, as a typed script run in the Console.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-enabled", "enabled", "ui-misc"),
    entry(
        "ui-misc-jobs-enabled-hint",
        "A job that is off never runs by its schedule or event.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-save", "Save jobs", "ui-misc"),
    entry(
        "ui-misc-jobs-save-hint",
        "Writes the jobs to scripts.toml, if the file reads back with no errors.",
        "ui-misc",
    ),
    entry("ui-misc-console-streams", "Streams:", "ui-misc"),
];
