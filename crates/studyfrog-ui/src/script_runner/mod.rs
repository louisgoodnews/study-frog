//! The runner in every instance (ADR 0013): scheduled jobs each minute their schedule matches, jobs
//! bound to lifecycle events, and runs asked for by name. Each run happens on a thread of its own; a
//! job still running is not started again.

use crate::control_conn::ConnCtx;
use crate::control_events::{EventBus, publish, subscribe};
use crate::script_events::EVENT_KINDS;
use crate::script_launch::{Launch, Route, finished_event, launch};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use studyfrog_config::paths::AppPaths;
use studyfrog_core::time::UnixMs;
use studyfrog_service::scripting::config::{
    Access, CONFIG_FILE, DEFAULT_TIMEOUT_SECS, ScriptJob, ScriptsConfig, access_name,
    parse_scripts_toml,
};
use studyfrog_service::scripting::due::{Ticker, find_job, jobs_for_event, tick};
use studyfrog_service::timezone::local_offset_minutes;

mod runner;
mod scheduler_step;

pub use runner::*;
pub use scheduler_step::*;
