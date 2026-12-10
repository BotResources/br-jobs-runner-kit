use serde_json::Value;
use uuid::Uuid;

use crate::model::{CallMode, JobContext, PayloadForm};
use crate::runner_type::RunnerType;

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateChildInput {
    pub job_id: Uuid,
    pub command_id: Uuid,
    pub runner_type: RunnerType,
    pub mode: CallMode,
    pub config: Option<Value>,
    pub payload: PayloadForm,
    pub max_attempts: Option<i64>,
    /// The keys that this creation adds to the context of the child Job. The
    /// child starts with the context of the Job of the Work; empty adds none.
    pub context: JobContext,
}

impl CreateChildInput {
    pub fn new(
        job_id: Uuid,
        command_id: Uuid,
        runner_type: RunnerType,
        mode: CallMode,
        payload: PayloadForm,
    ) -> Self {
        Self {
            job_id,
            command_id,
            runner_type,
            mode,
            config: None,
            payload,
            max_attempts: None,
            context: JobContext::new(),
        }
    }
}
