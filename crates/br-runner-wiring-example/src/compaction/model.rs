//! The model client of the compaction proof: the mock of br-llm-clients-mock, built with or
//! without the native compaction capability, and the replies it serves in order.

use std::num::NonZeroU32;

use br_llm_clients_core::{
    CacheRequirement, Capabilities, CapabilitiesSpec, ClientSettings, ReasoningLevel,
};
use br_llm_clients_mock::{MockClient, Reply, SequentialIdSource, Sketch};
use br_llm_messages::{
    BlockId, CompactionBlock, ContentBlock, EntryId, ModelName, ModelResponse, ResponseEnding,
    ResponseMetadata, Usage,
};
use uuid::Uuid;

use super::Failure;

pub const MODEL: &str = "scripted-model";
pub const TOOL: &str = "lookup";

/// A mock client. `native` sets the compaction capability: with it the harness asks for a native
/// summary, without it for a text summary.
pub fn model_client(native: bool) -> Result<MockClient, Failure> {
    model_client_from(native, 0)
}

/// A mock client whose response identities start at `first`, so that two agents of one thread
/// never answer with the same identity.
pub fn model_client_from(native: bool, first: u64) -> Result<MockClient, Failure> {
    let limit = NonZeroU32::new(4096).ok_or("a zero output limit")?;
    let settings = ClientSettings::new(
        ModelName::new(MODEL)?,
        ReasoningLevel::Off,
        CacheRequirement::NotRequired,
        CapabilitiesSpec::max_output_tokens_of(limit),
    );
    let capabilities = Capabilities::new(CapabilitiesSpec {
        compaction: native,
        ..CapabilitiesSpec::everything()
    })?;
    Ok(MockClient::builder(settings, capabilities)
        .id_source(SequentialIdSource::starting_at(first))
        .build())
}

fn usage(input: u64) -> Usage {
    Usage::of_input_tokens(input).with_output_tokens(10)
}

/// A final text answer whose call reports `input` input tokens.
pub fn text(answer: &str, input: u64) -> Result<Reply, Failure> {
    Ok(Reply::success(Sketch::new().text(answer).usage(usage(input))).build()?)
}

/// A call of the runner tool, reporting `input` input tokens.
pub fn tool_call(input: u64) -> Result<Reply, Failure> {
    Ok(Reply::success(
        Sketch::new()
            .tool_call(TOOL, "{}")
            .ending(ResponseEnding::tool_use())
            .usage(usage(input)),
    )
    .build()?)
}

/// A text answer cut by the output limit.
pub fn cut(answer: &str) -> Result<Reply, Failure> {
    Ok(Reply::success(
        Sketch::new()
            .text(answer)
            .ending(ResponseEnding::output_exhaustion())
            .usage(usage(5)),
    )
    .build()?)
}

/// A native summary: one compaction block. The mock gives the response the identities of the
/// request, so the entry id here is a placeholder.
pub fn native(summary: &str) -> Result<Reply, Failure> {
    let block = CompactionBlock::new(BlockId::from_uuid(Uuid::now_v7())?, summary)?;
    let response = ModelResponse::new(
        EntryId::from_uuid(Uuid::now_v7())?,
        vec![ContentBlock::Compaction(block)],
        ResponseEnding::finished(),
        ResponseMetadata::new().with_usage(usage(5)),
    )?;
    Ok(Reply::success(response).build()?)
}
