//! The scenario: one user, two agents on one thread, values given to each agent and to both, a
//! question addressed to one agent only, then questions after a compaction of each agent.

use br_llm_messages::{AgentId, Author, Turn};
use br_runner_wiring_example::compaction::Failure;
use br_runner_wiring_example::compaction::seed::{human_turn, reply_turn};

pub const A_CODE: &str = "TANGERINE-4471";
pub const B_NUMBER: &str = "8317402956618823";
pub const SHARED_CODE: &str = "MERIDIAN-7710";

/// The system prompt of `me`, who shares the thread with `other`.
pub fn prompt(me: &str, other: &str) -> String {
    format!(
        "You are {me}. You work with one user and with {other} on one shared thread: you see \
         the messages of the user to both agents and the replies of {other}. Answer only the \
         messages addressed to you, in one or two short sentences. You have a lookup tool; you do \
         not need it here."
    )
}

/// The thread before the compaction: the user's messages and the agents' replies.
pub fn history(
    a: AgentId,
    a_author: &Author,
    b: AgentId,
    b_author: &Author,
) -> Result<Vec<Turn>, Failure> {
    Ok(vec![
        human_turn(&format!(
            "Agent A, for this project, your reference code is {A_CODE}."
        ))?,
        reply_turn(
            a,
            a_author,
            &format!("Noted: my reference code is {A_CODE}."),
        )?,
        human_turn(&format!(
            "Agent B, for this project, your reference number is {B_NUMBER}."
        ))?,
        reply_turn(
            b,
            b_author,
            &format!("Noted: my reference number is {B_NUMBER}."),
        )?,
        human_turn(&format!(
            "Agent A and Agent B, the shared project code for both of you is {SHARED_CODE}."
        ))?,
        reply_turn(
            a,
            a_author,
            &format!("Noted: the shared project code is {SHARED_CODE}."),
        )?,
        reply_turn(
            b,
            b_author,
            &format!("Noted: the shared project code is {SHARED_CODE}."),
        )?,
        human_turn("Agent B, what is 19 × 29?")?,
        reply_turn(b, b_author, "19 × 29 = 551.")?,
        human_turn("Agent A, what is 3 + 5?")?,
        reply_turn(a, a_author, "3 + 5 = 8.")?,
        human_turn("Agent B, what is 12 + 30?")?,
        reply_turn(b, b_author, "12 + 30 = 42.")?,
    ])
}

/// The values each agent's summary must hold, character for character.
pub fn values(agent: char) -> &'static [&'static str] {
    match agent {
        'A' => &[A_CODE, SHARED_CODE],
        _ => &[B_NUMBER, SHARED_CODE, A_CODE],
    }
}

/// The questions after the compaction: the agent asked, the question, the values the answer
/// must give.
pub const QUESTIONS: [(char, &str, &[&str]); 4] = [
    (
        'A',
        "Agent A, what is your reference code, and what is the shared project code?",
        &[A_CODE, SHARED_CODE],
    ),
    (
        'A',
        "Agent A, who was asked 19 × 29, and what was the answer?",
        &["551"],
    ),
    (
        'B',
        "Agent B, what is your reference number, and the shared project code?",
        &[B_NUMBER, SHARED_CODE],
    ),
    ('B', "Agent B, what did the user give Agent A?", &[A_CODE]),
];

const CANDIDATE_A: &str = "This is the instruction for writing a summary. It is not a message of the conversation: do not quote it and do not list it as a request.

Summarize this conversation so that the work can continue from the summary alone.

- Copy every value a person gave exactly as written: numbers, codes, names, ids.
- Say who said what to whom.
- A message addressed to another agent is not a request to you.

Write plain text only. Do not call any tool.";

const CANDIDATE_B: &str = "This is the instruction for writing a summary. It is not a message of the conversation: do not quote it and do not list it as a request.

Summarize this conversation so that the work can continue from the summary alone, without asking anyone to repeat anything. Keep:
1. What people asked for, decided or set as a constraint, close to their own words.
2. Where things stand: what is done, and what is still open or expected next.
3. Details that would be hard to rebuild, copied exactly: every value a person gave (numbers, codes, names, ids, dates), names of documents and files, and results of tool calls.

Say who said what to whom. A message addressed to another agent is not a request to you; keep it as that agent's. Your own reasoning can be shortened to what it concluded.

Write plain text only. Do not call any tool.";

const CANDIDATE_C: &str = "This is the instruction for writing a summary. It is not a message of the conversation: do not quote it and do not list it as a request.

Summarize this conversation so that the work can continue from the summary alone. Start with the line \"Summary of the earlier part of this conversation:\", then write these sections:
- Values: every value a person gave (numbers, codes, names, ids), copied exactly as written, each with who gave it and to whom.
- Requests: each request, with who asked it and whom it was addressed to, and whether it is answered. A message addressed to another agent is not a request to you.
- Open work: what is left to do, and what it needs.

Write plain text only. Do not call any tool.";

/// The candidate instruction named `a`, `b` or `c`.
pub fn candidate(name: &str) -> Result<&'static str, Failure> {
    match name {
        "a" => Ok(CANDIDATE_A),
        "b" => Ok(CANDIDATE_B),
        "c" => Ok(CANDIDATE_C),
        other => Err(format!("LIVE_CANDIDATE {other} is not a, b or c").into()),
    }
}
