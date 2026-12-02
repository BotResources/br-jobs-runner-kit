//! Compaction wired the way a runner wires it: a ReAct node of br-agentic-nodes on the harness of
//! br-agentic-harness, over the Threads adapter of br-runner-threads and its test double, with the
//! mock model client of br-llm-clients-mock.

pub mod model;
pub mod rig;
pub mod seed;
pub mod shared;
pub mod tools;
pub mod written;

pub type Failure = Box<dyn std::error::Error + Send + Sync>;
