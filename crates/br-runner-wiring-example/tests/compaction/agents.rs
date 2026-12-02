//! Two agents on one thread, each wired with its own Threads adapter, harness and model client:
//! a compaction is one agent's checkpoint and changes nothing for the other.

use br_agentic_harness::{CompactOrder, CompactionReport, NotMadeReason, StoredCompaction};
use br_llm_messages::{
    AgentId, Author, Compaction, EntryView, IncomingEntry, PlainBlock, ProjectedThread, Turn,
    TurnEntry, TurnId,
};
use br_runner_wiring_example::compaction::Failure;
use br_runner_wiring_example::compaction::model::{
    model_client, model_client_from, text, tool_call,
};
use br_runner_wiring_example::compaction::rig::Rig;
use br_runner_wiring_example::compaction::seed::{human_turn, reply_turn};
use br_runner_wiring_example::compaction::shared::SharedThread;
use br_runner_wiring_example::compaction::written::Written;
use uuid::Uuid;

use crate::support::*;

const A_REPLY: &str = "marker-a-reply: half of the report";
const B_REPLY: &str = "marker-b-reply: the other half";
const B_LATER: &str = "marker-b-later: the appendix";
const SECOND: &str = "marker-second: add the appendix";
const THIRD: &str = "marker-third: add the charts";
const SUMMARY_A: &str = "marker-summary-a: the report is half written.";
const SUMMARY_A2: &str = "marker-summary-a2: the appendix is asked.";
const SUMMARY_B: &str = "marker-summary-b: the other half is written.";
const B_USAGE: u64 = 5000;
/// The first identity number of B's mock, far from A's.
const B_IDS: u64 = 1 << 40;

struct Pair {
    shared: SharedThread,
    a: Rig,
    b: Rig,
    /// The turn of B's first reply.
    b_reply: TurnId,
}

/// A thread holding the human request, a reply of A, then a reply of B.
async fn pair() -> Result<Pair, Failure> {
    let a = AgentId::from_uuid(Uuid::now_v7())?;
    let b = AgentId::from_uuid(Uuid::now_v7())?;
    let (a_author, b_author) = (Author::new("Analyst A")?, Author::new("Analyst B")?);
    let b_turn = reply_turn(b, &b_author, B_REPLY)?;
    let b_reply = b_turn.id();
    let shared = SharedThread::new(vec![
        human_turn(ASK)?,
        reply_turn(a, &a_author, A_REPLY)?,
        b_turn,
    ])?;
    let a = Rig::on_shared(&shared, a, a_author, model_client(false)?).await?;
    let b = Rig::on_shared(&shared, b, b_author, model_client_from(false, B_IDS)?).await?;
    Ok(Pair {
        shared,
        a,
        b,
        b_reply,
    })
}

fn closed(writes: &[Written]) -> usize {
    writes
        .iter()
        .filter(|w| matches!(w, Written::Closed { .. }))
        .count()
}

/// Waits until the adapters have sent `count` closings, then adds the writes to the thread.
async fn absorb_after(rig: &Rig, shared: &SharedThread, count: usize) -> Result<(), Failure> {
    writes_until(rig, "the closings", |w| closed(w) >= count).await?;
    shared.absorb()
}

/// A compaction order for `rig`'s agent, with the thread updated by what it wrote.
async fn order(rig: &Rig, shared: &SharedThread) -> Result<CompactionReport, Failure> {
    let before = closed(&writes_until(rig, "nothing", |_| true).await?);
    let report = rig.order(CompactOrder::new(instructions()?)).await?;
    if matches!(report, CompactionReport::Stored(_)) {
        absorb_after(rig, shared, before + 1).await?;
    }
    Ok(report)
}

fn stored(report: CompactionReport) -> Result<StoredCompaction, Failure> {
    match report {
        CompactionReport::Stored(stored) => Ok(stored),
        other => Err(format!("not stored: {other:?}").into()),
    }
}

fn view(shared: &SharedThread, agent: AgentId) -> Result<ProjectedThread, Failure> {
    Ok(shared.conversation()?.project_for(agent))
}

/// The first entry of a view when it is a compaction: the agent's checkpoint.
fn checkpoint(view: &ProjectedThread) -> Option<Compaction> {
    match view.entries().next()?.entry() {
        EntryView::Turn(TurnEntry::Compaction(c)) => Some(c.clone()),
        EntryView::Incoming(IncomingEntry::Compaction(c)) => Some(c.clone()),
        _ => None,
    }
}

fn holds(view: &ProjectedThread, text: &str) -> Result<bool, Failure> {
    Ok(view.to_json()?.contains(text))
}

/// The compaction of the stored thread with this identity.
fn recorded(shared: &SharedThread, stored: &StoredCompaction) -> Result<Compaction, Failure> {
    let conversation = shared.conversation()?;
    conversation
        .entries()
        .find_map(|placed| match placed.entry() {
            EntryView::Turn(TurnEntry::Compaction(c)) if c.id() == stored.entry => Some(c.clone()),
            _ => None,
        })
        .ok_or_else(|| "the compaction is not in the thread".into())
}

fn last_entry_id(turn: &Turn) -> Result<br_llm_messages::EntryId, Failure> {
    match turn {
        Turn::InputTurn(input) => input.entries().last().map(|e| e.id()),
        Turn::AITurn(ai) => ai.entries().last().map(TurnEntry::id),
        _ => None,
    }
    .ok_or_else(|| "an empty turn".into())
}

#[tokio::test]
async fn given_two_agents_on_a_thread_when_a_compaction_is_stored_for_a_then_a_view_starts_at_its_summary_and_b_view_is_byte_identical()
-> Res {
    let pair = pair().await?;
    let b_before = view(&pair.shared, pair.b.agent)?.to_json()?;
    pair.a.model.push_reply(text(SUMMARY_A, 30)?);

    let stored = stored(order(&pair.a, &pair.shared).await?)?;

    let a_view = view(&pair.shared, pair.a.agent)?;
    let first = checkpoint(&a_view).ok_or("A's view does not start at a compaction")?;
    assert_eq!(first.id(), stored.entry);
    assert_eq!(first.summary(), SUMMARY_A);
    for covered in [ASK, A_REPLY, B_REPLY] {
        assert!(!holds(&a_view, covered)?, "A's view still holds {covered}");
    }
    assert_eq!(
        view(&pair.shared, pair.b.agent)?.to_json()?,
        b_before,
        "B's view is unchanged, byte for byte"
    );
    let stored_thread = pair.shared.conversation()?.to_json()?;
    for kept in [ASK, A_REPLY, B_REPLY, SUMMARY_A] {
        assert!(stored_thread.contains(kept), "the thread keeps {kept}");
    }
    Ok(())
}

#[tokio::test]
async fn given_a_compaction_of_a_when_b_compacts_afterwards_then_each_compaction_is_its_agent_own_and_each_view_starts_at_its_agent_latest()
-> Res {
    let pair = pair().await?;
    pair.a.model.push_reply(text(SUMMARY_A, 30)?);
    let a_first = stored(order(&pair.a, &pair.shared).await?)?;
    let a_written = recorded(&pair.shared, &a_first)?;
    let second = human_turn(SECOND)?;
    let second_entry = last_entry_id(&second)?;
    pair.shared.push_turn(second)?;
    let a_before_b = view(&pair.shared, pair.a.agent)?.to_json()?;
    pair.b.model.push_reply(text(SUMMARY_B, 30)?);

    let b_first = stored(order(&pair.b, &pair.shared).await?)?;

    // B's compaction covers B's view: it ends at the second human message, not at A's entry.
    assert_eq!(b_first.covers_up_to, second_entry);
    assert_ne!(b_first.covers_up_to, a_first.covers_up_to);
    assert_eq!(
        recorded(&pair.shared, &a_first)?,
        a_written,
        "A's entry is untouched"
    );
    let b_view = view(&pair.shared, pair.b.agent)?;
    assert_eq!(checkpoint(&b_view).map(|c| c.id()), Some(b_first.entry));
    assert!(
        !holds(&b_view, SUMMARY_A)?,
        "A's summary is not in B's view"
    );
    assert_eq!(
        view(&pair.shared, pair.a.agent)?.to_json()?,
        a_before_b,
        "A's view is unchanged by B's compaction"
    );

    // A compacts again: A's view starts at A's latest compaction only, B's is unchanged.
    pair.shared.push_turn(human_turn(THIRD)?)?;
    let b_before_a = view(&pair.shared, pair.b.agent)?.to_json()?;
    pair.a.model.push_reply(text(SUMMARY_A2, 30)?);
    let a_second = stored(order(&pair.a, &pair.shared).await?)?;

    let a_view = view(&pair.shared, pair.a.agent)?;
    assert_eq!(checkpoint(&a_view).map(|c| c.id()), Some(a_second.entry));
    assert!(
        !holds(&a_view, SUMMARY_A)?,
        "A's earlier summary is left out"
    );
    assert!(!holds(&a_view, SUMMARY_B)?);
    assert_eq!(view(&pair.shared, pair.b.agent)?.to_json()?, b_before_a);
    let b_view = view(&pair.shared, pair.b.agent)?;
    assert_eq!(checkpoint(&b_view).map(|c| c.id()), Some(b_first.entry));
    Ok(())
}

#[tokio::test]
async fn given_a_compaction_of_a_when_each_agent_is_ordered_a_compaction_then_a_has_nothing_to_summarize_and_b_summarizes_its_own_view()
-> Res {
    let pair = pair().await?;
    pair.a.model.push_reply(text(SUMMARY_A, 30)?);
    stored(order(&pair.a, &pair.shared).await?)?;
    pair.b.model.push_reply(text(SUMMARY_B, 30)?);

    let a_again = order(&pair.a, &pair.shared).await?;
    let b_report = order(&pair.b, &pair.shared).await?;

    assert!(
        matches!(
            a_again,
            CompactionReport::NotMade {
                reason: NotMadeReason::NothingToSummarize
            }
        ),
        "{a_again:?}"
    );
    assert_eq!(pair.a.model.calls(), 1, "no second summary call for A");
    assert!(
        matches!(b_report, CompactionReport::Stored(_)),
        "{b_report:?}"
    );
    let b_request = requests(&pair.b.model)
        .pop()
        .ok_or("B made no summary call")?;
    let b_sent = b_request.history().to_json()?;
    assert!(b_sent.contains(ASK) && b_sent.contains(B_REPLY));
    assert!(!b_sent.contains(SUMMARY_A), "A's summary is not sent to B");
    Ok(())
}

#[tokio::test]
async fn given_two_agents_when_each_runs_with_a_policy_then_the_measure_holds_only_the_agent_own_calls_and_a_compaction_of_a_leaves_b_compacting()
-> Res {
    let pair = pair().await?;
    // B answers a new request once with a large context, under no policy.
    pair.shared.push_turn(human_turn(SECOND)?)?;
    pair.b.model.push_reply(text("marker-b-answer", B_USAGE)?);
    pair.b.open(None).await?;
    pair.b.run().await?;
    absorb_after(&pair.b, &pair.shared, 1).await?;
    assert!(pair.b.close().await.into_result()?.is_empty());

    // A runs under a policy: its measure comes from its own calls.
    pair.a.model.push_reply(tool_call(100)?);
    pair.a.model.push_reply(text(SUMMARY_A, 5)?);
    pair.a.model.push_reply(text(FINAL, 20)?);
    pair.a.open(Some(policy()?)).await?;
    assert_eq!(pair.a.run().await?, FINAL);
    absorb_after(&pair.a, &pair.shared, 2).await?;
    let a_reports = pair.a.close().await.into_result()?;
    let [CompactionReport::Stored(a_stored)] = a_reports.as_slice() else {
        return Err(format!("{a_reports:?}").into());
    };
    let a_before = a_stored.before.ok_or("no measure")?.get();
    assert!(
        a_before > THRESHOLD && a_before < B_USAGE,
        "A's measure {a_before} holds none of B's calls"
    );

    // B runs again under a policy, after A's compaction: B compacts its own view.
    pair.b.model.push_reply(tool_call(100)?);
    pair.b.model.push_reply(text(SUMMARY_B, 5)?);
    pair.b.model.push_reply(text(FINAL, 20)?);
    pair.b.open(Some(policy()?)).await?;
    assert_eq!(pair.b.run().await?, FINAL);
    let b_reports = pair.b.close().await.into_result()?;
    let [CompactionReport::Stored(b_stored)] = b_reports.as_slice() else {
        return Err(format!("{b_reports:?}").into());
    };
    let b_before = b_stored.before.ok_or("no measure")?.get();
    assert!(
        b_before > THRESHOLD && b_before < B_USAGE,
        "B's measure {b_before} holds only this run's calls"
    );
    let b_summary = requests(&pair.b.model)
        .into_iter()
        .find(is_summary_call)
        .ok_or("B made no summary call")?;
    assert!(!b_summary.history().to_json()?.contains(SUMMARY_A));
    Ok(())
}

/// The text of a projected output of `agent` in the turn `turn` of `view`.
fn output_of(view: &ProjectedThread, turn: TurnId, agent: AgentId) -> Option<(String, String)> {
    let input = view.turns().iter().find(|t| t.id() == turn)?.as_input()?;
    match input.entries() {
        [IncomingEntry::AgentOutput(output)] if output.agent() == agent => {
            let text = output
                .content()
                .iter()
                .filter_map(|block| match block {
                    PlainBlock::Text(text) => Some(text.text().as_str().to_owned()),
                    _ => None,
                })
                .collect::<String>();
            Some((output.author().as_str().to_owned(), text))
        }
        _ => None,
    }
}

#[tokio::test]
async fn given_replies_of_b_when_a_compacts_then_a_view_holds_b_outputs_recorded_after_the_entry_its_summary_covers_and_never_b_compaction()
-> Res {
    let pair = pair().await?;
    // Before: B's reply is an input turn of A's view, with B's text only.
    let before = view(&pair.shared, pair.a.agent)?;
    assert_eq!(
        output_of(&before, pair.b_reply, pair.b.agent),
        Some(("Analyst B".to_owned(), B_REPLY.to_owned()))
    );
    pair.a.model.push_reply(text(SUMMARY_A, 30)?);

    let a_first = stored(order(&pair.a, &pair.shared).await?)?;

    // The summary covers A's view up to its last entry: B's output.
    let b_output = last_entry_id(
        before
            .turns()
            .iter()
            .find(|t| t.id() == pair.b_reply)
            .ok_or("no B turn")?,
    )?;
    assert_eq!(a_first.covers_up_to, b_output);
    let after = view(&pair.shared, pair.a.agent)?;
    assert!(
        after.turns().iter().all(|t| t.id() != pair.b_reply),
        "B's covered reply is left out of A's view"
    );

    // A later reply of B follows A's checkpoint; B's compaction never enters A's view.
    let later = reply_turn(pair.b.agent, &pair.b.author, B_LATER)?;
    let later_id = later.id();
    pair.shared.push_turn(later)?;
    pair.b.model.push_reply(text(SUMMARY_B, 30)?);
    stored(order(&pair.b, &pair.shared).await?)?;
    let after = view(&pair.shared, pair.a.agent)?;
    assert_eq!(checkpoint(&after).map(|c| c.id()), Some(a_first.entry));
    assert_eq!(
        output_of(&after, later_id, pair.b.agent),
        Some(("Analyst B".to_owned(), B_LATER.to_owned()))
    );
    assert!(
        !holds(&after, SUMMARY_B)?,
        "B's compaction is not in A's view"
    );

    // What A's model is sent next holds the later reply of B and not the covered one.
    pair.a.model.push_reply(text(SUMMARY_A2, 30)?);
    stored(order(&pair.a, &pair.shared).await?)?;
    let sent = requests(&pair.a.model)
        .pop()
        .ok_or("no request")?
        .history()
        .to_json()?;
    assert!(sent.contains(B_LATER) && sent.contains(SUMMARY_A));
    assert!(!sent.contains(B_REPLY) && !sent.contains(SUMMARY_B));
    Ok(())
}
