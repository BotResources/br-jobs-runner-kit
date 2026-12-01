//! Live check of the ban on tool calls and the cache, on a real provider: per round, a warm-up
//! call (tools allowed), then (A) the text summary request without the ban and (B) the same
//! request with the ban (`tool_choice` none). Every round has its own prefix. Prints the read and
//! write tokens of every call.
//!
//! Run by hand, with the variables of `examples/live_compaction` (LIVE_PROVIDER, LIVE_MODEL,
//! LIVE_TTL and the credentials of the provider) and `LIVE_ROUNDS` (default 3). `LIVE_CONTROL=1`
//! sends the warm-up request twice instead, to measure how often the provider reads at all:
//! `cargo run -p br-runner-wiring-example --example live_tool_ban`

// Shared with live_compaction, which reads every field.
#[allow(dead_code)]
#[path = "live_compaction/setup.rs"]
mod setup;

use std::fmt::Write;
use std::process::ExitCode;
use std::time::Duration;

use br_llm_clients_common_call::{ObservedClient, RawUsageCell, Value};
use br_llm_clients_core::{BoxFuture, ClientRequest, OutputMode, StreamSink};
use br_llm_messages::{
    AgentId, BlockId, Conversation, ConversationId, EntryId, HumanId, HumanMessage, IncomingEntry,
    InputTurn, Perspective, PlainBlock, PlainText, ResponseDelta, TextBlock, Turn, TurnId, Uuid,
};
use br_runner_wiring_example::compaction::Failure;
use br_runner_wiring_example::compaction::tools::lookup;

const QUESTION: &str = "On which shelf is folder 0042? Answer with the number only.";
const SUMMARY: &str = "Summarize the conversation. Quote the pending human request word for word, then the work that remains.";

struct NoSink;

impl StreamSink for NoSink {
    fn send<'a>(&'a mut self, _delta: ResponseDelta) -> BoxFuture<'a, ()> {
        Box::pin(async {})
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            println!("live tool ban stopped: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Failure> {
    let choice = setup::Choice::from_env()?;
    let rounds: usize = std::env::var("LIVE_ROUNDS")
        .ok()
        .map(|r| r.parse())
        .transpose()?
        .unwrap_or(3);
    println!(
        "provider {}, model {}, cache ttl {}, rounds {rounds}",
        choice.provider, choice.model, choice.ttl
    );
    let control = std::env::var("LIVE_CONTROL").is_ok_and(|v| v == "1");
    let client = setup::client(&choice)?;
    for round in 1..=rounds {
        let warm = request()?;
        if control {
            call(&*client, round, "warm-up", &warm).await;
            pause().await;
            call(&*client, round, "same again", &warm).await;
            pause().await;
            continue;
        }
        let summary = warm.clone().with_last_user_text(PlainText::new(SUMMARY)?)?;
        let banned = summary.clone().with_tool_calls_forbidden();
        call(&*client, round, "warm-up", &warm).await;
        pause().await;
        call(&*client, round, "A, no ban", &summary).await;
        pause().await;
        call(&*client, round, "B, ban", &banned).await;
        pause().await;
    }
    Ok(())
}

async fn pause() {
    tokio::time::sleep(Duration::from_secs(3)).await;
}

async fn call(client: &dyn ObservedClient, round: usize, name: &str, request: &ClientRequest) {
    let cell = RawUsageCell::new();
    let outcome = client.call_observed(request, &mut NoSink, &cell).await;
    let report = outcome.report();
    let usage = report.usage();
    println!(
        "round {round} {name}: request id {}, input {}, cache read {}, cache write {}{}",
        report.request_id().unwrap_or("-"),
        usage.and_then(|u| u.input_tokens()).unwrap_or(0),
        usage.and_then(|u| u.cache_read_input_tokens()).unwrap_or(0),
        usage
            .and_then(|u| u.cache_creation_input_tokens())
            .unwrap_or(0),
        outcome
            .result()
            .err()
            .map(|e| format!(", error {e:?}"))
            .unwrap_or_default()
    );
    if let Some(raw) = cell.get() {
        println!("  raw usage: {}", Value::Object(raw));
    }
}

/// A request of about 4 900 tokens with one tool and a prefix of its own.
fn request() -> Result<ClientRequest, Failure> {
    let mut system = format!(
        "Run {}. You keep the archive below. You answer in one short sentence.\n",
        Uuid::now_v7()
    );
    for n in 1..=240 {
        let _ = writeln!(
            system,
            "Folder {n:04} is on shelf {} of aisle {}.",
            n % 17,
            n % 29
        );
    }
    let agent = AgentId::from_uuid(Uuid::now_v7())?;
    let human = HumanId::from_uuid(Uuid::now_v7())?;
    let text = PlainBlock::Text(TextBlock::new(
        BlockId::from_uuid(Uuid::now_v7())?,
        QUESTION,
    )?);
    let message = HumanMessage::new(EntryId::from_uuid(Uuid::now_v7())?, human, vec![text])?;
    let input = InputTurn::new(
        TurnId::from_uuid(Uuid::now_v7())?,
        vec![IncomingEntry::from(message)],
    )?;
    let conversation = Conversation::from_parts(
        ConversationId::from_uuid(Uuid::now_v7())?,
        vec![Turn::InputTurn(input)],
    )?;
    let history = Perspective::of(agent).project(&conversation);
    Ok(ClientRequest::new(
        Some(PlainText::new(system)?),
        history,
        TurnId::from_uuid(Uuid::now_v7())?,
        EntryId::from_uuid(Uuid::now_v7())?,
        vec![lookup()?.spec().clone()],
        OutputMode::Plain,
    )?)
}
