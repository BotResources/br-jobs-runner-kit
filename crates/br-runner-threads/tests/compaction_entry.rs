//! A Compaction entry of `br-llm-messages` through the adapter: the order flow
//! of the harness (an entry added to a turn with no state, then the closing of
//! that turn as Completed) and the read of a conversation that holds one.

mod support;

use br_agentic_contract::{AiTurnRef, ThreadRef};
use br_agentic_harness_contract::{HarnessHistory, StoredAnswer};
use br_llm_messages::{
    ClosureReason, Compaction, CompactionProducer, Conversation, EntryId, IncomingEntry, Turn,
    TurnClosure, TurnEntry, TurnEntryKind,
};
use br_runner_threads::test_double::{CommandBody, Operation};
use contract_threads::{Chunk, StreamSeal, seal_hash};
use support::adapter_wire::*;
use support::queue_kit::within;
use support::*;

fn compaction_covering(covered: EntryId, agent: br_llm_messages::AgentId) -> Compaction {
    Compaction::new(
        entry_id(),
        agent,
        "What was asked and what is left.",
        covered,
    )
    .expect("compaction")
    .with_producer(CompactionProducer::new("platform", "model-small-1").expect("producer"))
}

fn completed() -> TurnClosure {
    TurnClosure::new(entry_id(), ClosureReason::completed())
}

async fn add_to_a_turn_with_no_state(w: &World) -> (ThreadRef, AiTurnRef, TurnEntry) {
    let thread = thread_ref();
    let turn = turn_ref(w.agent);
    let entry = TurnEntry::from(compaction_covering(entry_id(), w.agent));
    w.access()
        .add_entry(&thread, turn.clone(), entry.clone())
        .await
        .expect("accepted");
    (thread, turn, entry)
}

#[tokio::test]
async fn a_compaction_added_to_a_turn_with_no_state_opens_the_ai_turn_and_is_one_entry_chunk() {
    let w = world().await;

    let (thread, turn, entry) = add_to_a_turn_with_no_state(&w).await;

    eventually("the chunk is taken", || w.threads.chunks().len() == 1).await;
    let stores = stores(&w.threads);
    assert_eq!(stores.len(), 1);
    assert!(is_streaming(&stores[0]));
    assert_eq!(stores[0].message_id, turn.id.as_uuid());
    assert_eq!(stores[0].thread_id, thread.as_uuid());
    assert_eq!(ai_of(&stores[0]).agent_id, w.agent.as_uuid());
    let chunks = chunks_of(&w.threads, turn.id.as_uuid());
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0].0, 0);
    assert!(matches!(chunks[0].1, Chunk::Entry { .. }));
    let sent = entry_of(&chunks[0].1);
    assert_eq!(sent, entry);
    assert_eq!(sent.kind(), TurnEntryKind::Compaction);
    assert!(matches!(w.threads.operations()[0], Operation::Command(_)));
    assert!(matches!(w.threads.operations()[1], Operation::Chunk { .. }));
}

#[tokio::test]
async fn the_turn_of_a_compaction_closes_completed_with_the_seal_of_its_one_chunk() {
    let w = world().await;
    let (thread, turn, _) = add_to_a_turn_with_no_state(&w).await;
    eventually("the chunk is taken", || w.threads.chunks().len() == 1).await;

    w.access()
        .close_turn(&thread, turn.clone(), completed())
        .await
        .expect("accepted");

    eventually("the closing is sent", || {
        w.threads
            .commands()
            .iter()
            .any(|command| matches!(command.body, CommandBody::Complete(_)))
    })
    .await;
    let chunks: Vec<Chunk> = chunks_of(&w.threads, turn.id.as_uuid())
        .into_iter()
        .map(|(_, chunk)| chunk)
        .collect();
    let expected = StreamSeal {
        last_seq: 0,
        hash: seal_hash(chunks.iter()).expect("hash"),
    };
    let closing = w
        .threads
        .commands()
        .into_iter()
        .find_map(|command| match command.body {
            CommandBody::Complete(complete) => Some(complete),
            _ => None,
        })
        .expect("a completion");
    assert_eq!(closing.seal, expected);
    assert!(
        w.threads
            .commands()
            .iter()
            .all(|command| !matches!(command.body, CommandBody::Fail(_)))
    );
    assert_eq!(stores(&w.threads).len(), 1, "no whole message is written");
}

#[tokio::test]
async fn the_history_port_reports_the_compaction_stored_once_its_closing_is_confirmed() {
    let w = world().await;
    let (thread, turn, entry) = add_to_a_turn_with_no_state(&w).await;
    w.access()
        .close_turn(&thread, turn, completed())
        .await
        .expect("accepted");

    let port: &dyn HarnessHistory = w.adapter.as_ref();
    let answer = within("stored", port.stored(&thread, entry.id()))
        .await
        .expect("known");

    assert_eq!(answer, StoredAnswer::Stored);
}

#[tokio::test]
async fn a_read_gives_back_a_conversation_that_holds_a_compaction_as_threads_holds_it() {
    let w = world().await;
    let thread = thread_ref();
    let earlier = notice_entry("earlier");
    let covered = earlier.id();
    let summary = compaction_covering(covered, w.agent);
    let held = Conversation::from_parts(
        br_llm_messages::ConversationId::from_uuid(thread.as_uuid()).expect("conversation id"),
        vec![
            Turn::InputTurn(input_turn(vec![earlier])),
            Turn::InputTurn(input_turn(vec![IncomingEntry::from(summary.clone())])),
        ],
    )
    .expect("conversation");
    let answered = held.clone();
    w.threads
        .answer_graphql(move |_document, _variables| Ok(context_answer(thread, &answered)));

    let read = w.access().read(&thread).await.expect("a conversation");

    assert_eq!(read, held);
    let compactions: Vec<&Compaction> = read
        .turns()
        .iter()
        .flat_map(|turn| match turn {
            Turn::InputTurn(input) => input.entries().iter().collect::<Vec<_>>(),
            _ => Vec::new(),
        })
        .filter_map(|entry| match entry {
            IncomingEntry::Compaction(compaction) => Some(compaction),
            _ => None,
        })
        .collect();
    assert_eq!(compactions, vec![&summary]);
    assert!(w.threads.commands().is_empty());
}
