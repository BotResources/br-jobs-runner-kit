use br_agentic_harness::{CompactionReport, SummaryKind};
use br_llm_clients_core::{RenderedPart, render_history};
use br_llm_messages::{IncomingEntry, Turn, TurnEntry};
use br_runner_wiring_example::compaction::model::{model_client, text, tool_call};
use br_runner_wiring_example::compaction::tools::TOOL_RESULT;
use br_runner_wiring_example::compaction::written::{Written, ai_entries, compactions};

use crate::support::*;

fn renders_tool_result(parts: &[RenderedPart]) -> bool {
    parts
        .iter()
        .any(|part| matches!(part, RenderedPart::ToolResult { .. }))
}

#[tokio::test]
async fn given_a_policy_when_a_tool_round_crosses_the_threshold_then_the_summary_call_is_made_at_the_boundary_and_the_reply_continues_from_the_checkpoint()
-> Res {
    let rig = asked(model_client(false)?).await?;
    rig.model.push_reply(tool_call(2000)?);
    rig.model.push_reply(text(SUMMARY, 5)?);
    rig.model.push_reply(text(FINAL, 20)?);
    rig.open(Some(policy()?)).await?;

    let answer = rig.run().await?;

    assert_eq!(answer, FINAL);
    let requests = requests(&rig.model);
    assert_eq!(requests.len(), 3, "step, summary, step");
    let (first, summary, next) = (&requests[0], &requests[1], &requests[2]);
    assert!(!is_summary_call(first) && is_summary_call(summary) && !is_summary_call(next));
    // The summary call is the request the agent would send next, plus the instruction.
    assert_eq!(summary.system(), first.system());
    assert_eq!(summary.tools(), first.tools());
    let first_messages = render_history(first)?;
    let summary_messages = render_history(summary)?;
    assert!(
        summary_messages
            .messages()
            .starts_with(first_messages.messages()),
        "the summary call starts as the kept request starts"
    );
    assert!(
        renders_tool_result(&parts(summary)?),
        "it covers the tool round"
    );
    assert!(
        summary
            .last_user_text()
            .is_some_and(|t| t.as_str().contains(BASE))
    );
    assert!(summary.tool_calls_forbidden());
    // The next step starts at the checkpoint.
    let next_parts = parts(next)?;
    assert!(
        matches!(next_parts.first(), Some(RenderedPart::Compaction(c)) if c.summary() == SUMMARY),
        "{next_parts:?}"
    );
    assert!(
        !renders_ask(&next_parts),
        "the covered request is not sent again"
    );
    assert!(
        !renders_tool_result(&next_parts),
        "the covered tool round is not sent again"
    );
    assert!(
        !next_parts
            .iter()
            .any(|p| matches!(p, RenderedPart::Text(t) if t.contains(TOOL_RESULT)))
    );
    // Threads holds the compaction in the open AI turn, right after the tool results.
    let writes = writes_until(&rig, "the closing", |w| {
        w.iter().any(|w| matches!(w, Written::Closed { .. }))
    })
    .await?;
    let entries = ai_entries(&writes);
    let results = entries
        .iter()
        .position(|(_, e)| matches!(e, TurnEntry::RuntimeToolResults(_)))
        .ok_or("no tool results written")?;
    let (results_message, results_entry) = entries[results];
    let (message, entry) = entries
        .get(results + 1)
        .ok_or("nothing after the results")?;
    assert_eq!(
        *message, results_message,
        "the compaction is in the open AI turn"
    );
    let TurnEntry::Compaction(compaction) = entry else {
        return Err(format!("not a compaction: {entry:?}").into());
    };
    assert_eq!(compaction.summary(), SUMMARY);
    assert_eq!(compaction.covers_up_to(), results_entry.id());
    assert!(
        compaction.replay().is_none(),
        "a text summary has no replay material"
    );
    assert_eq!(compactions(&writes).len(), 1);
    // One report, made at close.
    let reports = rig.close().await.into_result()?;
    let [CompactionReport::Stored(stored)] = reports.as_slice() else {
        return Err(format!("{reports:?}").into());
    };
    assert_eq!(stored.entry, compaction.id());
    assert_eq!(stored.kind, SummaryKind::Text);
    assert!(
        stored.before.is_some_and(|b| b.get() > THRESHOLD),
        "{stored:?}"
    );
    Ok(())
}

#[tokio::test]
async fn given_a_policy_when_the_final_answer_crosses_the_threshold_then_the_compaction_is_stored_in_a_new_input_turn_and_no_new_pass_starts()
-> Res {
    let rig = asked(model_client(false)?).await?;
    rig.model.push_reply(text(FINAL, 2000)?);
    rig.model.push_reply(text(SUMMARY, 5)?);
    rig.open(Some(policy()?)).await?;

    let answer = rig.run().await?;

    assert_eq!(answer, FINAL);
    assert_eq!(
        rig.model.calls(),
        2,
        "the stored compaction starts no new pass"
    );
    let writes = writes_until(&rig, "the compaction", |w| !compactions(w).is_empty()).await?;
    let input = writes
        .iter()
        .find_map(|w| match w {
            Written::Input { turn, .. } => match turn.as_ref() {
                Turn::InputTurn(input) => Some(input.clone()),
                _ => None,
            },
            _ => None,
        })
        .ok_or("no input turn written")?;
    assert!(
        matches!(input.entries(), [IncomingEntry::Compaction(c)] if c.summary() == SUMMARY),
        "{input:?}"
    );
    let reports = rig.close().await.into_result()?;
    assert!(
        matches!(reports.as_slice(), [CompactionReport::Stored(_)]),
        "{reports:?}"
    );
    Ok(())
}
