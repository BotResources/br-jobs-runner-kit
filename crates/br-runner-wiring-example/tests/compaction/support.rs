use std::time::Duration;

use br_agentic_harness::{CompactionPolicy, ContextTokens, Instructions};
use br_llm_clients_core::{ClientRequest, RenderedPart, render_history};
use br_llm_clients_mock::MockClient;
use br_runner_wiring_example::compaction::Failure;
use br_runner_wiring_example::compaction::rig::Rig;
use br_runner_wiring_example::compaction::seed::human_turn;
use br_runner_wiring_example::compaction::written::{Written, written};
use tokio::time::{Instant, sleep};

pub type Res = Result<(), Failure>;

pub const ASK: &str = "marker-ask: write the quarterly report";
pub const BASE: &str = "Summarize the conversation. Quote the pending human request word for word, then the work that remains.";
pub const SUMMARY: &str = "The human asked for the quarterly report. The lookup gave 42.";
pub const FINAL: &str = "The quarterly report: 42.";
pub const THRESHOLD: u64 = 1000;

pub fn instructions() -> Result<Instructions, Failure> {
    Ok(Instructions::new(BASE)?)
}

pub fn policy() -> Result<CompactionPolicy, Failure> {
    Ok(CompactionPolicy::new(instructions()?).with_threshold(ContextTokens::new(THRESHOLD)))
}

/// A rig whose thread holds one human request.
pub async fn asked(model: MockClient) -> Result<Rig, Failure> {
    Rig::new(model, |_, _| Ok(vec![human_turn(ASK)?])).await
}

pub fn requests(model: &MockClient) -> Vec<ClientRequest> {
    model
        .log()
        .iter()
        .map(|call| call.request().clone())
        .collect()
}

pub fn parts(request: &ClientRequest) -> Result<Vec<RenderedPart>, Failure> {
    Ok(render_history(request)?
        .messages()
        .iter()
        .flat_map(|message| message.parts().to_vec())
        .collect())
}

pub fn renders_ask(parts: &[RenderedPart]) -> bool {
    parts
        .iter()
        .any(|part| matches!(part, RenderedPart::Text(text) if text.contains(ASK)))
}

pub fn is_summary_call(request: &ClientRequest) -> bool {
    request.last_user_text().is_some() || request.compaction_instructions().is_some()
}

/// The writes, once `done` holds for them (the adapter sends its writes from its own lane).
pub async fn writes_until(
    rig: &Rig,
    what: &str,
    done: impl Fn(&[Written]) -> bool,
) -> Result<Vec<Written>, Failure> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let now = written(&rig.threads)?;
        if done(&now) {
            return Ok(now);
        }
        if Instant::now() >= deadline {
            return Err(format!("timed out waiting for {what}: {now:#?}").into());
        }
        sleep(Duration::from_millis(10)).await;
    }
}

/// The writes after a short settle, for a proof of absence.
pub async fn settled(rig: &Rig) -> Result<Vec<Written>, Failure> {
    sleep(Duration::from_millis(300)).await;
    written(&rig.threads)
}
