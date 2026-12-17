#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The setup assistant's fit rule, the ranking of the catalog, the catalog file and the setup guide.

use studyfrog_service::ollama::audit_types::{Audit, GpuInfo, Os};
use studyfrog_service::ollama::catalog::{CatalogModel, builtin_catalog, parse_catalog};
use studyfrog_service::ollama::client::{Installed, OllamaState, OllamaStatus, status_of};
use studyfrog_service::ollama::fit::{Fit, fit_of, rank, vram_free_of};
use studyfrog_service::ollama::guide::steps;

mod gib;
mod status_states_follow_the_probe;

use gib::*;
