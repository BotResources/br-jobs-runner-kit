use br_runner_jobs_client::{Content, JobContext};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Payload {
    Inline(Content),
    Kept(Content),
    Reference {
        service: String,
        document_id: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct JobSpec {
    pub payload: Payload,
    pub config: Option<Value>,
    /// The keys that the child Job adds to the context it inherits from the
    /// Job of the run: ids only. Empty adds none.
    pub context: JobContext,
}

impl JobSpec {
    pub fn new(payload: Payload) -> Self {
        Self {
            payload,
            config: None,
            context: JobContext::new(),
        }
    }

    #[must_use]
    pub fn with_config(mut self, config: Value) -> Self {
        self.config = Some(config);
        self
    }

    /// Sets the keys that the child Job adds to its context. Jobs gives the
    /// child the context of the Job of the run itself; a key of it given
    /// another value refuses the create (`context_conflict`).
    #[must_use]
    pub fn with_context(mut self, context: JobContext) -> Self {
        self.context = context;
        self
    }
}
