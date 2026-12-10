use std::sync::Arc;

use br_core_auth::Passport;
use contract_jobs::runner::{TriggerV3, WIRE_VERSION_V3};
use serde_json::Value;
use uuid::Uuid;

use super::ScriptedJobs;
use crate::backend::Backend;
use crate::model::JobContext;
use crate::work::{Unreadable, Work};

pub fn trigger_json(
    run_id: Uuid,
    job_id: Uuid,
    parent_job_id: Uuid,
    initial_job_id: Uuid,
    passport: &Passport,
) -> Result<Value, serde_json::Error> {
    trigger_json_with_context(
        run_id,
        job_id,
        parent_job_id,
        initial_job_id,
        passport,
        JobContext::new(),
    )
}

/// The trigger of version 3 of a Job whose context is `context`.
pub fn trigger_json_with_context(
    run_id: Uuid,
    job_id: Uuid,
    parent_job_id: Uuid,
    initial_job_id: Uuid,
    passport: &Passport,
    context: JobContext,
) -> Result<Value, serde_json::Error> {
    serde_json::to_value(TriggerV3 {
        version: WIRE_VERSION_V3,
        run_id,
        job_id,
        attempt: 1,
        parent_job_id,
        initial_job_id,
        passport: serde_json::to_value(passport)?,
        context,
        triggered_by: None,
        config: None,
        payload: None,
        mode: None,
        caller_address: None,
        restart: None,
    })
}

pub fn work_from_trigger(jobs: &Arc<ScriptedJobs>, trigger: Value) -> Result<Work, Unreadable> {
    Work::from_value(Arc::clone(jobs) as Arc<dyn Backend>, trigger, None)
}
