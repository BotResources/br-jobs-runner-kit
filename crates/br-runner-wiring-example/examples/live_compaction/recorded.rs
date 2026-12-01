//! The provider client as the harness sees it, with a record of every call: its kind, request
//! id, usage and raw usage. It may hide the native compaction of the model, so the harness asks
//! for a text summary.

use std::sync::Mutex;

use br_llm_clients_common_call::{ObservedClient, RawUsageCell, Value};
use br_llm_clients_core::{
    BoxFuture, CallOutcome, Capabilities, CapabilitiesSpec, Client, ClientRequest, ClientSettings,
    StreamSink,
};
use br_llm_messages::Usage;

#[derive(Debug, Clone)]
pub struct Line {
    pub kind: &'static str,
    pub tool_ban: bool,
    pub request_id: Option<String>,
    pub usage: Option<Usage>,
    pub raw_usage: Option<String>,
    pub error: Option<String>,
}

pub struct Recorded {
    inner: Box<dyn ObservedClient>,
    native: bool,
    lines: Mutex<Vec<Line>>,
}

impl Recorded {
    pub fn new(inner: Box<dyn ObservedClient>, native: bool) -> Self {
        Self {
            inner,
            native,
            lines: Mutex::new(Vec::new()),
        }
    }

    pub fn lines(&self) -> Vec<Line> {
        self.lines.lock().map(|l| l.clone()).unwrap_or_default()
    }
}

fn kind(request: &ClientRequest) -> &'static str {
    if request.compaction_instructions().is_some() {
        "native summary"
    } else if request.last_user_text().is_some() {
        "text summary"
    } else {
        "step"
    }
}

impl Client for Recorded {
    fn call<'a>(
        &'a self,
        request: &'a ClientRequest,
        sink: &'a mut dyn StreamSink,
    ) -> BoxFuture<'a, CallOutcome> {
        Box::pin(async move {
            let cell = RawUsageCell::new();
            let outcome = self.inner.call_observed(request, sink, &cell).await;
            let report = outcome.report();
            let line = Line {
                kind: kind(request),
                tool_ban: request.tool_calls_forbidden(),
                request_id: report.request_id().map(str::to_owned),
                usage: report.usage().cloned(),
                raw_usage: cell.get().map(|raw| Value::Object(raw).to_string()),
                error: outcome.result().err().map(|e| format!("{e:?}")),
            };
            if let Ok(mut lines) = self.lines.lock() {
                lines.push(line);
            }
            outcome
        })
    }

    fn settings(&self) -> &ClientSettings {
        self.inner.settings()
    }

    fn capabilities(&self) -> Capabilities {
        let declared = self.inner.capabilities();
        if self.native {
            return declared;
        }
        Capabilities::normalized(CapabilitiesSpec {
            compaction: false,
            ..declared.spec().clone()
        })
    }
}
