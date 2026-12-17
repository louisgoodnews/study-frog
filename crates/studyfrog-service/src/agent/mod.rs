//! The agent's connections and conversations: which models the user connected, where their keys are,
//! and one question to one model. Nothing here sends text unless the provider may receive it.

use crate::backup::set_private;
use crate::session::ServiceError;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::Path;
use studyfrog_agent::provider::{Message, Provider, Transport, host_of, may_send};
use studyfrog_agent::settings::{
    PROVIDERS_FILE, SECRETS_FILE, parse_providers, parse_secrets, provider_problem,
    render_providers, render_secrets,
};
use studyfrog_agent::wire::{build_request, parse_reply};

mod connections;
mod test_connection;

pub use connections::*;
pub use test_connection::*;
