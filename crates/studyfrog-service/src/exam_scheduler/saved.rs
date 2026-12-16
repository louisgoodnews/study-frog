//! Listing and deleting the exam plans saved in the open vault.

use studyfrog_calendar::exam_plan::ExamPlan;
use studyfrog_core::uid::Uid;
use studyfrog_store::exam_plan::{delete_exam_plan, list_exam_plans};

use crate::session::{ServiceError, VaultSession};

/// List all persisted exam plans in the open vault.
pub fn list_vault_exam_plans(session: &VaultSession) -> Result<Vec<ExamPlan>, ServiceError> {
    list_exam_plans(&session.conn).map_err(ServiceError::Store)
}

/// Delete a persisted exam plan by `id`.
pub fn delete_vault_exam_plan(session: &VaultSession, id: Uid) -> Result<bool, ServiceError> {
    delete_exam_plan(&session.conn, id).map_err(ServiceError::Store)
}
