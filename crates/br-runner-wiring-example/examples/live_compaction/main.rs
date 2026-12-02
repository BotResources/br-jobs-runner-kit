//! Live check of compaction on a real provider: a ReAct node wired through the harness, a low
//! threshold crossed by a tool round, the summary call, and the step after it. Prints the request
//! id, usage and raw usage of every call, and the compaction reports.
//!
//! Run by hand, with credentials in the environment (never printed):
//! `LIVE_PROVIDER=vertex|anthropic|bedrock LIVE_MODEL=<id> [LIVE_SUMMARY=text] [LIVE_TTL=5m|1h]
//! [LIVE_THRESHOLD=7000] cargo run -p br-runner-wiring-example --example live_compaction`
//! Vertex reads `VERTEX_AI_PROJECT_ID`, `VERTEX_AI_LOCATION`, `VERTEX_AI_CREDENTIALS_FILE`;
//! Anthropic reads `ANTHROPIC_API_KEY` and, optionally, `ANTHROPIC_BASE_URL`; Bedrock reads
//! `AWS_REGION`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and `AWS_SESSION_TOKEN` (SigV4).
//! After the first reply a further question is asked on the same thread.

mod recorded;
mod scenario;
mod setup;

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use br_agentic_harness::{
    CompactionPolicy, CompactionReport, ContextTokens, Instructions, SummaryKind,
};
use br_agentic_nodes::ThinkingExpectation;
use br_runner_wiring_example::compaction::Failure;
use br_runner_wiring_example::compaction::rig::{Rig, RigParts};
use br_runner_wiring_example::compaction::seed::human_turn;

use br_llm_messages::{AgentId, Author};
use br_runner_wiring_example::compaction::shared::SharedThread;
use br_runner_wiring_example::compaction::written::{Written, written};
use uuid::Uuid;

use crate::recorded::{Line, Recorded};
use crate::setup::Choice;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            println!("live compaction stopped: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<bool, Failure> {
    let choice = Choice::from_env()?;
    println!(
        "provider {}, model {}, summary {}, cache ttl {}, threshold {}",
        choice.provider,
        choice.model,
        if choice.native { "native" } else { "text" },
        choice.ttl,
        choice.threshold
    );
    let model = Recorded::new(setup::client(&choice)?, choice.native);
    let parts = RigParts {
        prompt: scenario::prompt(),
        tool_result: Some(scenario::tool_result()),
        step_timeout: Duration::from_secs(180),
        // The model may answer without thinking even at a reasoning level above Off.
        thinking: ThinkingExpectation::NotExpected,
    };
    // The thread is shared so that the writes of the first reply, its compaction included,
    // are in the thread the further reply reads.
    let shared = SharedThread::new(vec![human_turn(scenario::ASK)?])?;
    let rig = Rig::on_shared_with(
        &shared,
        AgentId::from_uuid(Uuid::now_v7())?,
        Author::new("Analyst")?,
        model,
        parts,
    )
    .await?;
    let policy = CompactionPolicy::new(Instructions::new(scenario::BASE)?)
        .with_threshold(ContextTokens::new(choice.threshold));
    rig.open(Some(policy.clone())).await?;
    let answer = rig.run().await;
    let closed = rig.close().await;
    if let Err(error) = settle(&shared, 1).await {
        // The writes as the adapter sent them, to show which id the fold could not resolve.
        for op in shared.threads.operations() {
            match op {
                br_runner_threads::test_double::Operation::Chunk {
                    message_id,
                    seq,
                    chunk,
                } => {
                    let text = serde_json::to_string(&chunk).unwrap_or_default();
                    println!(
                        "chunk {message_id} seq {seq}: {}",
                        &text[..text.len().min(300)]
                    );
                }
                br_runner_threads::test_double::Operation::Command(c) => {
                    let text = format!("{:?}", c.body);
                    println!("command: {}", &text[..text.len().min(200)]);
                }
                _ => {}
            }
        }
        return Err(error);
    }
    shared.push_turn(human_turn(scenario::FURTHER)?)?;
    rig.open(Some(policy)).await?;
    let further = rig.run().await;
    let further_closed = rig.close().await;
    let lines = Arc::clone(&rig.model).lines();
    for (n, line) in lines.iter().enumerate() {
        print_line(n + 1, line);
    }
    match &answer {
        Ok(text) => println!("answer: {text}"),
        Err(error) => println!("the run failed: {error}"),
    }
    match &further {
        Ok(text) => println!("further answer: {text}"),
        Err(error) => println!("the further reply failed: {error}"),
    }
    let reports = closed.into_result()?;
    for report in further_closed.into_result()? {
        println!("report of the further reply: {}", describe(&report));
    }
    for report in &reports {
        println!("report: {}", describe(report));
    }
    let expected = if choice.native {
        SummaryKind::Native
    } else {
        SummaryKind::Text
    };
    let stored = reports
        .iter()
        .any(|r| matches!(r, CompactionReport::Stored(s) if s.kind == expected));
    let failed = reports
        .iter()
        .any(|r| matches!(r, CompactionReport::Failed { .. }));
    let ok = answer.is_ok() && stored && !failed && further.is_ok_and(|t| t.contains("121"));
    println!("{}", if ok { "PASS" } else { "FAIL" });
    Ok(ok)
}

fn print_line(n: usize, line: &Line) {
    let usage = line.usage.as_ref();
    println!(
        "call {n}: {}{}, request id {}, input {}, output {}, cache read {}, cache write {}{}",
        line.kind,
        if line.tool_ban { " (tool ban)" } else { "" },
        line.request_id.as_deref().unwrap_or("-"),
        count(usage.and_then(|u| u.input_tokens())),
        count(usage.and_then(|u| u.output_tokens())),
        count(usage.and_then(|u| u.cache_read_input_tokens())),
        count(usage.and_then(|u| u.cache_creation_input_tokens())),
        line.error
            .as_ref()
            .map(|e| format!(", error {e}"))
            .unwrap_or_default()
    );
    if let Some(raw) = &line.raw_usage {
        println!("  raw usage: {raw}");
    }
}

fn count(value: Option<u64>) -> String {
    value.map_or_else(|| "-".to_owned(), |v| v.to_string())
}

fn describe(report: &CompactionReport) -> String {
    match report {
        CompactionReport::Stored(s) => format!(
            "stored, kind {:?}, measured before {:?}",
            s.kind,
            s.before.map(|b| b.get())
        ),
        other => format!("{other:?}"),
    }
}

/// Waits until the adapter has sent `count` closings, then adds the writes to the thread.
async fn settle(shared: &SharedThread, count: usize) -> Result<(), Failure> {
    for _ in 0..500 {
        let closed = written(&shared.threads)?
            .iter()
            .filter(|w| matches!(w, Written::Closed { .. }))
            .count();
        if closed >= count {
            return shared.absorb();
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    Err("the writes did not reach the thread".into())
}
