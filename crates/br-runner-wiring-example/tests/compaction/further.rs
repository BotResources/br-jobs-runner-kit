//! A further reply after a compaction stored at the end of a reply. The shared thread stores the
//! writes as Threads does: it mints its own id for each turn closure, so the compaction must not
//! cover up to a closure the agent built.

use br_agentic_harness::CompactionReport;
use br_llm_messages::{AgentId, Author};
use br_runner_wiring_example::compaction::model::{model_client, native, text};
use br_runner_wiring_example::compaction::rig::Rig;
use br_runner_wiring_example::compaction::seed::human_turn;
use br_runner_wiring_example::compaction::shared::SharedThread;
use br_runner_wiring_example::compaction::written::{Written, compactions};
use uuid::Uuid;

use crate::support::*;

const FURTHER: &str = "marker-further: and the yearly total?";
const FURTHER_ANSWER: &str = "marker-further-answer: 168.";

async fn further_reply(native_summary: bool) -> Res {
    let shared = SharedThread::new(vec![human_turn(ASK)?])?;
    let rig = Rig::on_shared(
        &shared,
        AgentId::from_uuid(Uuid::now_v7())?,
        Author::new("Analyst")?,
        model_client(native_summary)?,
    )
    .await?;
    rig.model.push_reply(text(FINAL, 200)?);
    rig.model.push_reply(if native_summary {
        native(SUMMARY)?
    } else {
        text(SUMMARY, 5)?
    });
    rig.open(Some(policy()?)).await?;
    assert_eq!(rig.run().await?, FINAL);
    let reports = rig.close().await.into_result()?;
    assert!(
        matches!(reports.as_slice(), [CompactionReport::Stored(_)]),
        "{reports:?}"
    );
    writes_until(&rig, "the closing and the compaction", |w| {
        !compactions(w).is_empty() && w.iter().any(|w| matches!(w, Written::Closed { .. }))
    })
    .await?;

    shared.absorb()?;

    shared.push_turn(human_turn(FURTHER)?)?;
    rig.model.push_reply(text(FURTHER_ANSWER, 5)?);
    rig.open(Some(policy()?)).await?;
    assert_eq!(rig.run().await?, FURTHER_ANSWER);
    rig.close().await.into_result()?;
    let request = requests(&rig.model)
        .last()
        .cloned()
        .ok_or("no further call")?;
    let parts = parts(&request)?;
    assert!(
        !renders_ask(&parts),
        "the further reply starts at the summary: {parts:?}"
    );
    Ok(())
}

#[tokio::test]
async fn given_a_text_compaction_stored_at_the_end_of_a_reply_when_threads_mints_the_closure_id_then_the_thread_takes_it_and_a_further_reply_starts_at_the_summary()
-> Res {
    further_reply(false).await
}

#[tokio::test]
async fn given_a_native_compaction_stored_at_the_end_of_a_reply_when_threads_mints_the_closure_id_then_the_thread_takes_it_and_a_further_reply_starts_at_the_summary()
-> Res {
    further_reply(true).await
}
