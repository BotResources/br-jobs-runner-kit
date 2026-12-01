//! The one runner tool of the compaction proof.

use std::sync::Arc;

use br_agentic_contract::{
    PortFuture, ResultStream, Tool, ToolBlock, ToolCode, ToolContent, ToolFault,
};
use br_graph_contract::CancelView;
use br_llm_clients_core::{Parameters, ToolSpec};
use br_llm_messages::{OpaqueJson, ToolName};

use super::Failure;
use super::model::TOOL;

pub const TOOL_RESULT: &str = "the quarterly figures: 42";

struct Lookup(String);

impl ToolCode for Lookup {
    fn call<'a>(
        &'a self,
        _arguments: &'a OpaqueJson,
        _cancel: CancelView,
        _result: &'a mut dyn ResultStream,
    ) -> PortFuture<'a, Result<ToolContent, ToolFault>> {
        Box::pin(async move {
            let block = ToolBlock::text(self.0.as_str()).map_err(ToolFault::new)?;
            Ok(ToolContent::new(vec![block], false))
        })
    }
}

pub fn lookup() -> Result<Tool, Failure> {
    lookup_giving(TOOL_RESULT)
}

/// The lookup tool, giving `result` at every call.
pub fn lookup_giving(result: impl Into<String>) -> Result<Tool, Failure> {
    let spec = ToolSpec::new(
        ToolName::new(TOOL)?,
        "looks up the figures",
        Parameters::new(Vec::new())?,
    )?;
    Ok(Tool::new(spec, Arc::new(Lookup(result.into()))))
}
