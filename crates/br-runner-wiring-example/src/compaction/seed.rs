//! The thread as Threads holds it before the proof acts: built with br-llm-messages and served to
//! the reads of the Threads adapter through the test double.

use br_llm_messages::{
    AITurn, AgentId, Author, BlockId, ClosureReason, ContentBlock, Conversation, ConversationId,
    EntryId, HumanId, HumanMessage, IncomingEntry, InputTurn, ModelResponse, PlainBlock,
    ResponseEnding, ResponseMetadata, TextBlock, Turn, TurnClosure, TurnEntry, TurnId,
};
use br_runner_threads::test_double::MemoryThreads;
use serde_json::{Value, json};
use uuid::Uuid;

use super::Failure;

fn block(text: &str) -> Result<TextBlock, Failure> {
    Ok(TextBlock::new(BlockId::from_uuid(Uuid::now_v7())?, text)?)
}

/// An input turn with one human message.
pub fn human_turn(text: &str) -> Result<Turn, Failure> {
    let message = HumanMessage::new(
        EntryId::from_uuid(Uuid::now_v7())?,
        HumanId::from_uuid(Uuid::now_v7())?,
        vec![PlainBlock::Text(block(text)?)],
    )?;
    Ok(Turn::InputTurn(InputTurn::new(
        TurnId::from_uuid(Uuid::now_v7())?,
        vec![IncomingEntry::HumanMessage(message)],
    )?))
}

/// A finished reply of the agent: one text answer, closed Completed.
pub fn reply_turn(agent: AgentId, author: &Author, text: &str) -> Result<Turn, Failure> {
    let mut turn = AITurn::open(TurnId::from_uuid(Uuid::now_v7())?, agent, author.clone());
    let response = ModelResponse::new(
        EntryId::from_uuid(Uuid::now_v7())?,
        vec![ContentBlock::Text(block(text)?)],
        ResponseEnding::finished(),
        ResponseMetadata::new(),
    )?;
    turn.push_entry(TurnEntry::ModelResponse(response))?;
    turn.push_entry(TurnEntry::TurnClosure(TurnClosure::new(
        EntryId::from_uuid(Uuid::now_v7())?,
        ClosureReason::completed(),
    )))?;
    Ok(Turn::AITurn(turn))
}

pub fn conversation(id: ConversationId, turns: Vec<Turn>) -> Result<Conversation, Failure> {
    Ok(Conversation::from_parts(id, turns)?)
}

/// Serves `conversation` to every read of the thread context, as Threads answers it.
pub fn serve(threads: &MemoryThreads, conversation: &Conversation) -> Result<(), Failure> {
    let document: Value = serde_json::from_str(&conversation.to_json()?)?;
    let thread_id = conversation.id().as_uuid();
    threads.answer_graphql(move |_document, _variables| {
        Ok(json!({ "threadsContext": {
            "threadId": thread_id,
            "conversation": document.clone(),
            "projectedThread": null,
            "members": [],
            "resources": [],
        } }))
    });
    Ok(())
}
