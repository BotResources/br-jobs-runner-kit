//! What the Threads adapter sent to Threads, read back from the test double as library values.

use br_llm_messages::{ClosureReason, Turn, TurnEntry};
use br_runner_threads::test_double::{CommandBody, MemoryThreads, Operation};
use contract_threads::{AiDelivery, Chunk, MessageTurn};
use uuid::Uuid;

use super::Failure;

/// One write, in the order the adapter sent it.
#[derive(Debug, Clone)]
pub enum Written {
    /// A message of a human or of the runtime: its turn, as stored.
    Input { message: Uuid, turn: Box<Turn> },
    /// An AI turn opened for streaming.
    OpenAi { message: Uuid, agent: Uuid },
    /// An entry chunk of an AI turn.
    Entry {
        message: Uuid,
        entry: Box<TurnEntry>,
    },
    /// The closing of an AI turn.
    Closed {
        message: Uuid,
        reason: Option<ClosureReason>,
        failed: bool,
    },
}

pub fn written(threads: &MemoryThreads) -> Result<Vec<Written>, Failure> {
    let mut out = Vec::new();
    for operation in threads.operations() {
        match operation {
            Operation::Command(command) => match command.body {
                CommandBody::Store(store) => match store.message {
                    MessageTurn::User(user) => out.push(Written::Input {
                        message: store.message_id,
                        turn: Box::new(user.entry.to_turn()?),
                    }),
                    MessageTurn::Ai(ai) => match ai.delivery {
                        AiDelivery::Streaming => out.push(Written::OpenAi {
                            message: store.message_id,
                            agent: ai.agent_id,
                        }),
                        AiDelivery::Completed { turn, .. } => out.push(Written::Input {
                            message: store.message_id,
                            turn: Box::new(turn.to_turn()?),
                        }),
                    },
                },
                CommandBody::Complete(complete) => out.push(Written::Closed {
                    message: complete.message_id,
                    reason: complete
                        .closure
                        .map(|c| c.to_closure_reason())
                        .transpose()?,
                    failed: false,
                }),
                CommandBody::Fail(fail) => out.push(Written::Closed {
                    message: fail.message_id,
                    reason: fail.closure.map(|c| c.to_closure_reason()).transpose()?,
                    failed: true,
                }),
                CommandBody::CreateThread(_) => {}
            },
            Operation::Chunk {
                message_id,
                chunk: Chunk::Entry { entry },
                ..
            } => out.push(Written::Entry {
                message: message_id,
                entry: Box::new(entry.to_entry()?),
            }),
            Operation::Chunk { .. } | Operation::Graphql { .. } => {}
        }
    }
    Ok(out)
}

/// The entries written in AI turns, with the message that holds each.
pub fn ai_entries(written: &[Written]) -> Vec<(Uuid, &TurnEntry)> {
    written
        .iter()
        .filter_map(|w| match w {
            Written::Entry { message, entry } => Some((*message, entry.as_ref())),
            _ => None,
        })
        .collect()
}

/// The Compaction entries written anywhere: in an AI turn or in an input turn.
pub fn compactions(written: &[Written]) -> Vec<br_llm_messages::Compaction> {
    let mut out = Vec::new();
    for w in written {
        match w {
            Written::Entry { entry, .. } => {
                if let TurnEntry::Compaction(c) = entry.as_ref() {
                    out.push(c.clone());
                }
            }
            Written::Input { turn, .. } => match turn.as_ref() {
                Turn::InputTurn(input) => {
                    for entry in input.entries() {
                        if let br_llm_messages::IncomingEntry::Compaction(c) = entry {
                            out.push(c.clone());
                        }
                    }
                }
                Turn::AITurn(ai) => {
                    for entry in ai.entries() {
                        if let TurnEntry::Compaction(c) = entry {
                            out.push(c.clone());
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
    out
}
