//! Live check of compaction on a real provider: a ReAct node wired through the harness, a low
//! threshold crossed by a tool round, the summary call, and the step after it. Prints the request
//! id, usage and raw usage of every call, and the compaction reports.
//!
//! Run by hand, with credentials in the environment (never printed):
//! `LIVE_PROVIDER=vertex|anthropic LIVE_MODEL=<id> [LIVE_SUMMARY=text] [LIVE_TTL=5m|1h]
//! [LIVE_THRESHOLD=7000] cargo run -p br-runner-wiring-example --example live_compaction`
//! Vertex reads `VERTEX_AI_PROJECT_ID`, `VERTEX_AI_LOCATION`, `VERTEX_AI_CREDENTIALS_FILE`;
//! Anthropic reads `ANTHROPIC_API_KEY` and, optionally, `ANTHROPIC_BASE_URL`.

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
    let rig = Rig::with_parts(model, parts, |_, _| Ok(vec![human_turn(scenario::ASK)?])).await?;
    let policy = CompactionPolicy::new(Instructions::new(scenario::BASE)?)
        .with_threshold(ContextTokens::new(choice.threshold));
    rig.open(Some(policy)).await?;
    let answer = rig.run().await;
    let closed = rig.close().await;
    let lines = Arc::clone(&rig.model).lines();
    for (n, line) in lines.iter().enumerate() {
        print_line(n + 1, line);
    }
    match &answer {
        Ok(text) => println!("answer: {text}"),
        Err(error) => println!("the run failed: {error}"),
    }
    let reports = closed.into_result()?;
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
    let ok = answer.is_ok() && stored && !failed;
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
