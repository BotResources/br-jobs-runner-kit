//! Live check of the summary text on a real provider: two agents on one thread, a compaction
//! ordered for each, then questions that need the values of the summary. Prints each summary,
//! each answer, a check of the values and the request id of every call.
//!
//! Run by hand, with credentials in the environment (never printed):
//! `LIVE_PROVIDER=anthropic|vertex LIVE_MODEL=<id> LIVE_CANDIDATE=a|b|c [LIVE_SUMMARY=text]
//! [LIVE_CUSTOM=<additional instructions>] [LIVE_FRAMING=bare] cargo run -p
//! br-runner-wiring-example --example live_summary`
//! `LIVE_SUMMARY=text` hides the native compaction of the model. `LIVE_FRAMING=bare` is the
//! control of the framing: each question is asked on a thread of its own agent that holds the
//! summary as a plain human message, rendered as the text form of a Compaction was before it
//! was framed.

#[allow(dead_code)]
#[path = "../live_compaction/recorded.rs"]
mod recorded;
mod scenario;
#[allow(dead_code)]
#[path = "../live_compaction/setup.rs"]
mod setup;

use std::process::ExitCode;
use std::time::Duration;

use br_agentic_harness::{CompactOrder, CompactionReport, Instructions};
use br_agentic_nodes::ThinkingExpectation;
use br_llm_messages::{
    AgentId, Author, BlockId, EntryId, EntryView, HumanId, HumanMessage, IncomingEntry, InputTurn,
    PlainBlock, TextBlock, Turn, TurnEntry, TurnId,
};
use br_runner_wiring_example::compaction::Failure;
use br_runner_wiring_example::compaction::rig::{Rig, RigParts};
use br_runner_wiring_example::compaction::seed::human_turn;
use br_runner_wiring_example::compaction::shared::SharedThread;
use br_runner_wiring_example::compaction::written::{Written, written};
use uuid::Uuid;

use recorded::Recorded;
use setup::Choice;

const STEP: Duration = Duration::from_secs(120);

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

struct Agent {
    name: char,
    rig: Rig<Recorded>,
}

fn parts(me: &str, other: &str) -> RigParts {
    RigParts {
        prompt: scenario::prompt(me, other),
        tool_result: None,
        step_timeout: STEP,
        thinking: ThinkingExpectation::NotExpected,
    }
}

fn optional(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

async fn agent(
    shared: &SharedThread,
    choice: &Choice,
    name: char,
    id: AgentId,
    author: &Author,
) -> Result<Agent, Failure> {
    let (me, other) = if name == 'A' {
        ("Agent A", "Agent B")
    } else {
        ("Agent B", "Agent A")
    };
    let model = Recorded::new(setup::client(choice)?, choice.native);
    let rig = Rig::on_shared_with(shared, id, author.clone(), model, parts(me, other)).await?;
    Ok(Agent { name, rig })
}

/// Waits until the adapters have sent `count` closings, then adds the writes to the thread.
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

fn closings(shared: &SharedThread) -> Result<usize, Failure> {
    Ok(written(&shared.threads)?
        .iter()
        .filter(|w| matches!(w, Written::Closed { .. }))
        .count())
}

fn summary_of(shared: &SharedThread, entry: EntryId) -> Result<String, Failure> {
    shared
        .conversation()?
        .entries()
        .find_map(|placed| match placed.entry() {
            EntryView::Turn(TurnEntry::Compaction(c)) if c.id() == entry => {
                Some(c.summary().to_owned())
            }
            _ => None,
        })
        .ok_or_else(|| "the compaction is not in the thread".into())
}

/// One question to `agent` on `shared`: the human message, then one run of its node.
async fn ask(shared: &SharedThread, agent: &Agent, question: &str) -> Result<String, Failure> {
    shared.push_turn(human_turn(question)?)?;
    let before = closings(shared)?;
    agent.rig.open(None).await?;
    let answer = agent.rig.run().await;
    settle(shared, before + 1).await?;
    agent.rig.close().await.into_result()?;
    answer
}

fn human(text: &str) -> Result<IncomingEntry, Failure> {
    Ok(IncomingEntry::HumanMessage(HumanMessage::new(
        EntryId::from_uuid(Uuid::now_v7())?,
        HumanId::from_uuid(Uuid::now_v7())?,
        vec![PlainBlock::Text(TextBlock::new(
            BlockId::from_uuid(Uuid::now_v7())?,
            text,
        )?)],
    )?))
}

fn check(label: &str, text: &str, values: &[&str]) {
    let missing: Vec<&&str> = values.iter().filter(|v| !text.contains(**v)).collect();
    if missing.is_empty() {
        println!("check {label}: every value is present");
    } else {
        println!("check {label}: MISSING {missing:?}");
    }
}

async fn run() -> Result<(), Failure> {
    let choice = Choice::from_env()?;
    let candidate_name = optional("LIVE_CANDIDATE").ok_or("LIVE_CANDIDATE is not set")?;
    let candidate = scenario::candidate(&candidate_name)?;
    let custom = optional("LIVE_CUSTOM");
    let bare = optional("LIVE_FRAMING").as_deref() == Some("bare");
    println!(
        "provider {}, model {}, summary {}, candidate {candidate_name}, additional instructions {}, framing {}",
        choice.provider,
        choice.model,
        if choice.native {
            "native when declared"
        } else {
            "text"
        },
        custom.as_deref().unwrap_or("none"),
        if bare { "bare (control)" } else { "framed" },
    );
    let (a, b) = (
        AgentId::from_uuid(Uuid::now_v7())?,
        AgentId::from_uuid(Uuid::now_v7())?,
    );
    let (a_author, b_author) = (Author::new("Agent A")?, Author::new("Agent B")?);
    let shared = SharedThread::new(scenario::history(a, &a_author, b, &b_author)?)?;
    let agents = [
        agent(&shared, &choice, 'A', a, &a_author).await?,
        agent(&shared, &choice, 'B', b, &b_author).await?,
    ];
    let mut instructions = Instructions::new(candidate)?;
    if let Some(custom) = &custom {
        instructions = instructions.with_custom(custom.clone());
    }

    let mut summaries = Vec::new();
    for agent in &agents {
        let before = closings(&shared)?;
        let report = agent
            .rig
            .order(CompactOrder::new(instructions.clone()))
            .await?;
        let CompactionReport::Stored(stored) = &report else {
            println!(
                "\n=== summary of Agent {}: NOT STORED {report:?}",
                agent.name
            );
            summaries.push(None);
            continue;
        };
        settle(&shared, before + 1).await?;
        let summary = summary_of(&shared, stored.entry)?;
        println!(
            "\n=== summary of Agent {} ({:?}):\n{summary}\n=== end",
            agent.name, stored.kind
        );
        check(
            &format!("summary of Agent {}", agent.name),
            &summary,
            scenario::values(agent.name),
        );
        summaries.push(Some(summary));
    }

    for (name, question, values) in scenario::QUESTIONS {
        let index = usize::from(name == 'B');
        let agent = &agents[index];
        let answer = if bare {
            let Some(summary) = &summaries[index] else {
                continue;
            };
            let control = SharedThread::new(vec![Turn::InputTurn(InputTurn::new(
                TurnId::from_uuid(Uuid::now_v7())?,
                vec![human(summary)?],
            )?)])?;
            let (me, other) = if name == 'A' {
                ("Agent A", "Agent B")
            } else {
                ("Agent B", "Agent A")
            };
            let author = if name == 'A' { &a_author } else { &b_author };
            let fresh = Agent {
                name,
                rig: Rig::on_shared_with(
                    &control,
                    agent.rig.agent,
                    author.clone(),
                    Recorded::new(setup::client(&choice)?, choice.native),
                    parts(me, other),
                )
                .await?,
            };
            let answer = ask(&control, &fresh, question).await;
            print_lines(&format!("control Agent {name}"), &fresh.rig);
            answer
        } else {
            ask(&shared, agent, question).await
        };
        match answer {
            Ok(answer) => {
                println!("\n>>> {question}\n<<< Agent {name}: {answer}");
                check(&format!("answer of Agent {name}"), &answer, values);
            }
            Err(error) => println!("\n>>> {question}\n<<< Agent {name}: ERROR {error}"),
        }
    }
    println!();
    for agent in &agents {
        print_lines(&format!("Agent {}", agent.name), &agent.rig);
    }
    Ok(())
}

fn print_lines(who: &str, rig: &Rig<Recorded>) {
    for (n, line) in rig.model.lines().iter().enumerate() {
        let usage = line.usage.as_ref();
        println!(
            "{who} call {}: {}, request id {}, input {}, output {}{}",
            n + 1,
            line.kind,
            line.request_id.as_deref().unwrap_or("-"),
            usage
                .and_then(|u| u.input_tokens())
                .map_or("-".to_owned(), |v| v.to_string()),
            usage
                .and_then(|u| u.output_tokens())
                .map_or("-".to_owned(), |v| v.to_string()),
            line.error
                .as_ref()
                .map(|e| format!(", error {e}"))
                .unwrap_or_default()
        );
    }
}
