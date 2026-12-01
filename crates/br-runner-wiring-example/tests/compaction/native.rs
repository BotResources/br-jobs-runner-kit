use br_agentic_harness::{CompactOrder, CompactionReport, SummaryKind};
use br_llm_clients_core::RenderedPart;
use br_runner_wiring_example::compaction::model::{model_client, native, text, tool_call};
use br_runner_wiring_example::compaction::rig::Rig;
use br_runner_wiring_example::compaction::seed::{human_turn, reply_turn};
use br_runner_wiring_example::compaction::written::{Written, compactions};

use crate::support::*;

#[tokio::test]
async fn given_a_client_that_declares_native_compaction_when_the_threshold_is_crossed_then_the_harness_asks_for_a_native_summary_and_stores_its_block()
-> Res {
    let rig = asked(model_client(true)?).await?;
    rig.model.push_reply(tool_call(2000)?);
    rig.model.push_reply(native(SUMMARY)?);
    rig.model.push_reply(text(FINAL, 20)?);
    rig.open(Some(policy()?)).await?;

    let answer = rig.run().await?;

    assert_eq!(answer, FINAL);
    let requests = requests(&rig.model);
    assert_eq!(requests.len(), 3);
    let summary = &requests[1];
    assert!(
        summary
            .compaction_instructions()
            .is_some_and(|t| t.as_str().contains(BASE))
    );
    assert!(summary.last_user_text().is_none(), "never both forms");
    let next_parts = parts(&requests[2])?;
    assert!(
        matches!(next_parts.first(), Some(RenderedPart::Compaction(c)) if c.summary() == SUMMARY),
        "{next_parts:?}"
    );
    let writes = writes_until(&rig, "the closing", |w| {
        w.iter().any(|w| matches!(w, Written::Closed { .. }))
    })
    .await?;
    let [compaction] = compactions(&writes)
        .try_into()
        .map_err(|c| format!("{c:?}"))?;
    assert_eq!(compaction.summary(), SUMMARY);
    // The mock reports no provider name, so the entry has no producer (core 0.6 intent).
    assert!(compaction.producer().is_none());
    let reports = rig.close().await.into_result()?;
    let [CompactionReport::Stored(stored)] = reports.as_slice() else {
        return Err(format!("{reports:?}").into());
    };
    assert_eq!(stored.kind, SummaryKind::Native);
    Ok(())
}

#[tokio::test]
async fn given_a_client_that_declares_native_compaction_when_the_service_orders_a_compaction_then_the_request_asks_for_a_native_summary()
-> Res {
    let rig = Rig::new(model_client(true)?, |agent, author| {
        Ok(vec![
            human_turn(ASK)?,
            reply_turn(agent, author, "Half of the report.")?,
        ])
    })
    .await?;
    rig.model.push_reply(native(SUMMARY)?);

    let report = rig.order(CompactOrder::new(instructions()?)).await?;

    assert!(
        matches!(&report, CompactionReport::Stored(s) if s.kind == SummaryKind::Native),
        "{report:?}"
    );
    let requests = requests(&rig.model);
    assert_eq!(requests.len(), 1);
    assert!(requests[0].compaction_instructions().is_some());
    assert!(requests[0].last_user_text().is_none());
    Ok(())
}

#[tokio::test]
async fn given_a_client_without_native_compaction_when_the_threshold_is_crossed_then_the_harness_asks_for_a_text_summary()
-> Res {
    let rig = asked(model_client(false)?).await?;
    rig.model.push_reply(tool_call(2000)?);
    rig.model.push_reply(text(SUMMARY, 5)?);
    rig.model.push_reply(text(FINAL, 20)?);
    rig.open(Some(policy()?)).await?;

    rig.run().await?;

    let requests = requests(&rig.model);
    let summary = requests.get(1).ok_or("no summary call")?;
    assert!(summary.compaction_instructions().is_none());
    assert!(summary.last_user_text().is_some());
    assert!(summary.tool_calls_forbidden());
    let reports = rig.close().await.into_result()?;
    assert!(
        matches!(reports.as_slice(), [CompactionReport::Stored(s)] if s.kind == SummaryKind::Text),
        "{reports:?}"
    );
    Ok(())
}
