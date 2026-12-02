//! One thread shared by several agents. The test double answers every read with the thread as it
//! stands, and `absorb` adds to it what the Threads adapters wrote, as Threads stores it, so each
//! agent reads the thread as the other agents left it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use br_llm_messages::{
    AITurn, AgentId, Author, ClosureReason, Conversation, ConversationId, DeltaOutcome, EntryId,
    ResponseDraft, Turn, TurnClosure, TurnEntry, TurnId,
};
use br_runner_threads::test_double::{CommandBody, MemoryThreads, Operation};
use contract_threads::{AiDelivery, Chunk, MessageTurn};
use serde_json::{Value, json};
use uuid::Uuid;

use super::Failure;

pub struct SharedThread {
    pub threads: MemoryThreads,
    pub conversation: ConversationId,
    state: Arc<Mutex<Conversation>>,
    absorbed: Mutex<usize>,
}

fn poisoned<T>(_: T) -> Failure {
    "the shared thread lock is poisoned".into()
}

impl SharedThread {
    /// A thread holding `turns`, served to every read of the thread context.
    pub fn new(turns: Vec<Turn>) -> Result<Self, Failure> {
        let conversation = ConversationId::from_uuid(Uuid::now_v7())?;
        let state = Arc::new(Mutex::new(Conversation::from_parts(conversation, turns)?));
        let threads = MemoryThreads::new();
        let served = state.clone();
        threads.answer_graphql(move |_document, _variables| {
            let document: Value = served
                .lock()
                .map_err(|_| "the shared thread lock is poisoned".to_owned())
                .and_then(|c| c.to_json().map_err(|e| e.to_string()))
                .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
                .unwrap_or(Value::Null);
            Ok(json!({ "threadsContext": {
                "threadId": conversation.as_uuid(),
                "conversation": document,
                "projectedThread": null,
                "members": [],
                "resources": [],
            } }))
        });
        Ok(Self {
            threads,
            conversation,
            state,
            absorbed: Mutex::new(0),
        })
    }

    /// A turn that reaches the thread from outside the agents, for example a human message.
    pub fn push_turn(&self, turn: Turn) -> Result<(), Failure> {
        self.state.lock().map_err(poisoned)?.push_turn(turn)?;
        Ok(())
    }

    /// Adds to the thread every write of the adapters not added yet, as Threads orders them:
    /// the commands in the order they were sent; the chunks of a message (a model response
    /// streamed as deltas is added when it completes) before the closing of that message, as
    /// the seal of the closing covers them. The commands and the chunks travel on two lanes.
    pub fn absorb(&self) -> Result<(), Failure> {
        let operations = self.threads.operations();
        let mut absorbed = self.absorbed.lock().map_err(poisoned)?;
        let mut state = self.state.lock().map_err(poisoned)?;
        let new = &operations[(*absorbed).min(operations.len())..];
        let mut chunks: Vec<(Uuid, u64, &Chunk)> = new
            .iter()
            .filter_map(|o| match o {
                Operation::Chunk {
                    message_id,
                    seq,
                    chunk,
                } => Some((*message_id, *seq, chunk)),
                _ => None,
            })
            .collect();
        chunks.sort_by_key(|(message, seq, _)| (*message, *seq));
        let mut drafts: HashMap<EntryId, ResponseDraft> = HashMap::new();
        let mut folded: Vec<Uuid> = Vec::new();
        let mut fold = |state: &mut Conversation, message: Uuid| -> Result<(), Failure> {
            if folded.contains(&message) {
                return Ok(());
            }
            folded.push(message);
            for (_, _, chunk) in chunks.iter().filter(|(m, _, _)| *m == message) {
                apply_chunk(state, &mut drafts, message, chunk)?;
            }
            Ok(())
        };
        for operation in new {
            let Operation::Command(command) = operation else {
                continue;
            };
            match &command.body {
                CommandBody::Complete(c) => fold(&mut state, c.message_id)?,
                CommandBody::Fail(f) => fold(&mut state, f.message_id)?,
                _ => {}
            }
            apply_command(&mut state, operation)?;
        }
        // The chunks of a message still streaming.
        let open: Vec<Uuid> = chunks.iter().map(|(m, _, _)| *m).collect();
        for message in open {
            fold(&mut state, message)?;
        }
        *absorbed = operations.len();
        Ok(())
    }

    pub fn conversation(&self) -> Result<Conversation, Failure> {
        Ok(self.state.lock().map_err(poisoned)?.clone())
    }

    /// The thread as `agent` receives it, as JSON text.
    pub fn view(&self, agent: AgentId) -> Result<String, Failure> {
        Ok(self.conversation()?.project_for(agent).to_json()?)
    }
}

fn closure(reason: Option<ClosureReason>) -> Result<TurnEntry, Failure> {
    Ok(TurnEntry::TurnClosure(TurnClosure::new(
        EntryId::from_uuid(Uuid::now_v7())?,
        reason.unwrap_or_else(ClosureReason::completed),
    )))
}

fn apply_chunk(
    state: &mut Conversation,
    drafts: &mut HashMap<EntryId, ResponseDraft>,
    message: Uuid,
    chunk: &Chunk,
) -> Result<(), Failure> {
    let turn = TurnId::from_uuid(message)?;
    match chunk {
        Chunk::Entry { entry } => state.push_entry(&turn, entry.to_entry()?)?,
        Chunk::Delta { delta } => {
            let delta = delta.to_delta()?;
            let draft = drafts
                .entry(delta.entry())
                .or_insert_with(|| ResponseDraft::new(delta.turn(), delta.entry()));
            if matches!(draft.apply(&delta)?, DeltaOutcome::Completed { .. }) {
                let response = drafts
                    .remove(&delta.entry())
                    .and_then(ResponseDraft::into_response)
                    .ok_or("a completed draft without a response")?;
                state.push_entry(&turn, TurnEntry::ModelResponse(response))?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn apply_command(state: &mut Conversation, operation: &Operation) -> Result<(), Failure> {
    let Operation::Command(command) = operation else {
        return Ok(());
    };
    match &command.body {
        CommandBody::Store(store) => match &store.message {
            MessageTurn::User(user) => state.push_turn(user.entry.to_turn()?)?,
            MessageTurn::Ai(ai) => match &ai.delivery {
                AiDelivery::Streaming => state.push_turn(Turn::AITurn(AITurn::open(
                    TurnId::from_uuid(store.message_id)?,
                    AgentId::from_uuid(ai.agent_id)?,
                    Author::new(ai.author_name.clone())?,
                )))?,
                AiDelivery::Completed { turn, .. } => state.push_turn(turn.to_turn()?)?,
            },
        },
        CommandBody::Complete(complete) => state.push_entry(
            &TurnId::from_uuid(complete.message_id)?,
            closure(
                complete
                    .closure
                    .as_ref()
                    .map(|c| c.to_closure_reason())
                    .transpose()?,
            )?,
        )?,
        CommandBody::Fail(fail) => state.push_entry(
            &TurnId::from_uuid(fail.message_id)?,
            closure(
                fail.closure
                    .as_ref()
                    .map(|c| c.to_closure_reason())
                    .transpose()?,
            )?,
        )?,
        CommandBody::CreateThread(_) => {}
    }
    Ok(())
}
