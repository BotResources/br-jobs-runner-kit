mod input;
mod live;
#[cfg(test)]
mod tests;

use std::fmt;
use std::sync::{Arc, Weak};

use uuid::Uuid;

use crate::backend::BoxFuture;
use crate::endwait::{EndStore, EndWait};
use crate::error::Error;
use crate::model::{Content, JobContext, ResultRef, check_additions};
use crate::queue::{QueueWriter, WriteEnd};
use crate::work::WorkCore;

pub use input::CreateChildInput;

pub(crate) trait CallerPort: Send + Sync {
    /// The context of the Job of the Work that the handle calls for.
    fn work_context(&self) -> &JobContext;

    fn upload_payload(&self, job_id: Uuid, content: Content) -> Result<WriteEnd, Error>;

    fn create_child(&self, input: CreateChildInput) -> Result<WriteEnd, Error>;

    fn read_result(&self, result: ResultRef, keep: bool) -> BoxFuture<'_, Result<Content, Error>>;

    fn finish(&self, job_id: Uuid, command_id: Uuid) -> Result<WriteEnd, Error>;

    fn cancel(&self, job_id: Uuid, command_id: Uuid) -> Result<WriteEnd, Error>;

    fn end_wait(&self, child_job_id: Uuid) -> EndWait;
}

#[derive(Clone)]
pub struct CallerHandle {
    port: Arc<dyn CallerPort>,
}

impl CallerHandle {
    pub(crate) fn live(core: Arc<WorkCore>, writer: QueueWriter, ends: Weak<EndStore>) -> Self {
        Self::from_port(Arc::new(live::Live { core, writer, ends }))
    }

    pub(crate) fn from_port(port: Arc<dyn CallerPort>) -> Self {
        Self { port }
    }

    pub fn upload_payload(&self, job_id: Uuid, content: Content) -> Result<WriteEnd, Error> {
        self.port.upload_payload(job_id, content)
    }

    /// Hands over the create of a child Job. The keys that `input.context`
    /// adds are checked first against the context of the Work, with the rules
    /// and the reason codes of the jobs service: a refusal is `InvalidInput`
    /// whose text starts with `invalid_context`, `context_conflict` or
    /// `context_too_large`, and nothing is handed over.
    pub fn create_child(&self, input: CreateChildInput) -> Result<WriteEnd, Error> {
        check_additions(self.port.work_context(), &input.context)?;
        self.port.create_child(input)
    }

    pub async fn read_result(&self, result: ResultRef, keep: bool) -> Result<Content, Error> {
        self.port.read_result(result, keep).await
    }

    pub fn finish(&self, job_id: Uuid, command_id: Uuid) -> Result<WriteEnd, Error> {
        self.port.finish(job_id, command_id)
    }

    pub fn cancel(&self, job_id: Uuid, command_id: Uuid) -> Result<WriteEnd, Error> {
        self.port.cancel(job_id, command_id)
    }

    pub fn end_wait(&self, child_job_id: Uuid) -> EndWait {
        self.port.end_wait(child_job_id)
    }
}

impl fmt::Debug for CallerHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallerHandle").finish_non_exhaustive()
    }
}

impl fmt::Display for CallerHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a caller handle")
    }
}
