use br_agentic_harness::{CompactOrder, CompactionReport, NotMadeReason, SummaryKind};
use br_llm_messages::{ClosureReason, TurnEntry};
use br_runner_wiring_example::compaction::model::{model_client, text};
use br_runner_wiring_example::compaction::rig::Rig;
use br_runner_wiring_example::compaction::seed::{human_turn, reply_turn};
use br_runner_wiring_example::compaction::written::Written;

use crate::support::*;

#[tokio::test]
async fn given_a_finished_reply_when_the_service_orders_a_compaction_then_one_summary_call_stores_the_compaction_in_a_new_ai_turn_closed_completed()
-> Res {
    let rig = Rig::new(model_client(false)?, |agent, author| {
        Ok(vec![
            human_turn(ASK)?,
            reply_turn(agent, author, "Half of the report.")?,
        ])
    })
    .await?;
    rig.model.push_reply(text(SUMMARY, 30)?);

    let report = rig.order(CompactOrder::new(instructions()?)).await?;

    let CompactionReport::Stored(stored) = &report else {
        return Err(format!("{report:?}").into());
    };
    assert_eq!(stored.kind, SummaryKind::Text);
    assert_eq!(stored.before, None, "an order does not measure");
    assert!(stored.usage.is_some());
    let requests = requests(&rig.model);
    assert_eq!(requests.len(), 1, "one summary call, the node does not run");
    let summary = &requests[0];
    assert!(
        summary
            .last_user_text()
            .is_some_and(|t| t.as_str().contains(BASE))
    );
    assert!(summary.tool_calls_forbidden());
    assert!(
        renders_ask(&parts(summary)?),
        "the summary call sees the thread"
    );
    let writes = writes_until(&rig, "the closing", |w| {
        w.iter().any(|w| matches!(w, Written::Closed { .. }))
    })
    .await?;
    let [
        Written::OpenAi { message, agent },
        Written::Entry {
            message: entry_message,
            entry,
        },
        Written::Closed {
            message: closed,
            reason,
            failed,
        },
    ] = writes.as_slice()
    else {
        return Err(format!("{writes:#?}").into());
    };
    assert_eq!(*agent, rig.agent.as_uuid());
    assert_eq!(entry_message, message);
    assert_eq!(closed, message);
    assert!(!failed);
    assert_eq!(reason.as_ref(), Some(&ClosureReason::completed()));
    let TurnEntry::Compaction(compaction) = entry.as_ref() else {
        return Err(format!("{entry:?}").into());
    };
    assert_eq!(compaction.summary(), SUMMARY);
    assert_eq!(compaction.agent(), rig.agent);
    assert_eq!(compaction.id(), stored.entry);
    assert_eq!(compaction.covers_up_to(), stored.covers_up_to);
    assert!(compaction.replay().is_none());
    Ok(())
}

#[tokio::test]
async fn given_an_empty_thread_when_the_service_orders_a_compaction_then_nothing_is_called_nor_written()
-> Res {
    let rig = Rig::new(model_client(false)?, |_, _| Ok(Vec::new())).await?;

    let report = rig.order(CompactOrder::new(instructions()?)).await?;

    assert!(
        matches!(
            report,
            CompactionReport::NotMade {
                reason: NotMadeReason::NothingToSummarize
            }
        ),
        "{report:?}"
    );
    assert_eq!(rig.model.calls(), 0);
    assert!(settled(&rig).await?.is_empty());
    Ok(())
}
