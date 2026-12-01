use br_agentic_harness::{CompactionPolicy, Keep};
use br_runner_wiring_example::compaction::model::{model_client, text, tool_call};
use br_runner_wiring_example::compaction::written::{Written, compactions};

use crate::support::*;

async fn runs_as_before(policy: Option<CompactionPolicy>) -> Res {
    let rig = asked(model_client(false)?).await?;
    rig.model.push_reply(tool_call(2000)?);
    rig.model.push_reply(text(FINAL, 2000)?);
    rig.open(policy).await?;

    let answer = rig.run().await?;

    assert_eq!(answer, FINAL);
    let requests = requests(&rig.model);
    assert_eq!(requests.len(), 2, "no call is added");
    assert!(!requests.iter().any(is_summary_call));
    let writes = writes_until(&rig, "the closing", |w| {
        w.iter().any(|w| matches!(w, Written::Closed { .. }))
    })
    .await?;
    assert!(compactions(&writes).is_empty(), "no entry is added");
    let reports = rig.close().await.into_result()?;
    assert!(reports.is_empty(), "{reports:?}");
    Ok(())
}

#[tokio::test]
async fn given_no_policy_when_the_context_grows_then_the_run_behaves_as_before() -> Res {
    runs_as_before(None).await
}

#[tokio::test]
async fn given_a_policy_with_no_threshold_when_the_context_grows_then_the_run_behaves_as_before()
-> Res {
    runs_as_before(Some(CompactionPolicy::new(instructions()?))).await
}

#[tokio::test]
async fn given_a_policy_that_keeps_messages_when_the_run_is_opened_then_the_open_is_refused() -> Res
{
    let rig = asked(model_client(false)?).await?;

    let opened = rig.open(Some(policy()?.with_keep(Keep::Messages(2)))).await;

    assert!(
        opened.is_err(),
        "a keep other than zero is not served in this minor"
    );
    Ok(())
}
