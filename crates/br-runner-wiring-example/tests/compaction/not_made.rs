use br_agentic_harness::{CompactionReport, NotMadeReason};
use br_llm_clients_mock::Reply;
use br_llm_messages::TurnEntry;
use br_runner_wiring_example::compaction::Failure;
use br_runner_wiring_example::compaction::model::{cut, model_client, text, tool_call};
use br_runner_wiring_example::compaction::written::{Written, ai_entries, compactions};

use crate::support::*;

/// A reply whose summary call gives `summary`: the reply goes on with the full history, the
/// final answer crosses the threshold again and no second summary call is made.
async fn reply_with_summary(summary: Reply, reason: NotMadeReason) -> Res {
    let rig = asked(model_client(false)?).await?;
    rig.model.push_reply(tool_call(2000)?);
    rig.model.push_reply(summary);
    rig.model.push_reply(text(FINAL, 2000)?);
    rig.open(Some(policy()?)).await?;

    let answer = rig.run().await?;

    assert_eq!(answer, FINAL, "the reply goes on");
    let requests = requests(&rig.model);
    assert_eq!(
        requests.len(),
        3,
        "step, summary, step: no second summary call in the run"
    );
    assert!(is_summary_call(&requests[1]));
    assert!(renders_ask(&parts(&requests[2])?), "nothing was compacted");
    let writes = writes_until(&rig, "the closing", |w| {
        w.iter().any(|w| matches!(w, Written::Closed { .. }))
    })
    .await?;
    assert!(compactions(&writes).is_empty());
    let results = ai_entries(&writes)
        .iter()
        .filter(|(_, e)| matches!(e, TurnEntry::RuntimeToolResults(_)))
        .count();
    assert_eq!(results, 1, "the tool of the summary answer is not run");
    let reports = rig.close().await.into_result()?;
    let [CompactionReport::NotMade { reason: got }] = reports.as_slice() else {
        return Err(format!("{reports:?}").into());
    };
    assert_eq!(*got, reason);
    Ok(())
}

#[tokio::test]
async fn given_a_summary_answer_that_is_a_tool_call_when_the_threshold_is_crossed_then_the_report_is_not_made_and_the_reply_continues()
-> Res {
    reply_with_summary(tool_call(5)?, NotMadeReason::ToolCall).await
}

#[tokio::test]
async fn given_a_summary_answer_cut_by_the_output_limit_when_the_threshold_is_crossed_then_the_report_is_not_made_and_the_reply_continues()
-> Result<(), Failure> {
    reply_with_summary(cut(SUMMARY)?, NotMadeReason::OutputExhausted).await
}
