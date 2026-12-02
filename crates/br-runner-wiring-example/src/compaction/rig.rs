//! A runner's wiring of a ReAct node on the harness, over the Threads adapter and its test double:
//! the client adapter around the model client, the harness incoming adapter as the node's
//! incoming port, the run opened with a compaction policy and closed for its reports, and the
//! compaction order call.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use br_agentic_contract::memory::{FixedThreadPort, FixedToolsPort, MemoryAgentPort, Record};
use br_agentic_contract::{
    AgentLabel, PortError, PortFuture, ReactOutcome, ReactOutcomePort, RunContext, ThreadRef,
    WebAccess,
};
use br_agentic_harness::{
    Closed, CompactOrder, CompactionOrderCall, CompactionPolicy, CompactionReport, Harness,
    HarnessHistory, RunEnd, RunLifecycle,
};
use br_agentic_harness_contract::{Seed, TurnRef};
use br_agentic_nodes::{
    AuthorSource, FallbackList, ModelClient, Ports, ReactAgent, ReactSpec, Settings, StepLimit,
    ThinkingExpectation, Timeouts,
};
use br_graph_contract::{CancelToken, Event, Input, InstanceId, Node, State};
use br_llm_clients_core::Client;
use br_llm_clients_mock::MockClient;
use br_llm_messages::{AgentId, Author, ConversationId, Turn, TurnId};
use br_runner_threads::test_double::MemoryThreads;
use uuid::Uuid;

use super::Failure;
use super::seed;
use super::shared::SharedThread;
use super::tools::{lookup, lookup_giving};
use crate::fields::{AddLine, Report};
use crate::ports::StaticPrompt;
use crate::threads::thread_adapter;

pub const PROMPT: &str = "You are the analyst. Use the lookup tool for figures.";

struct LastText;

impl ReactOutcomePort<Report> for LastText {
    fn update<'a>(
        &'a self,
        _snapshot: &'a Report,
        outcome: &'a ReactOutcome,
    ) -> PortFuture<'a, Result<AddLine, PortError>> {
        Box::pin(async move {
            let text = outcome
                .response()
                .blocks()
                .iter()
                .filter_map(|block| match block {
                    br_llm_messages::ContentBlock::Text(text) => {
                        Some(text.text().as_str().to_owned())
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("");
            Ok(AddLine(text))
        })
    }
}

/// What a rig is built with, past its model client and its thread.
pub struct RigParts {
    pub prompt: String,
    pub tool_result: Option<String>,
    /// The bound of one model call and of one tool call.
    pub step_timeout: Duration,
    pub thinking: ThinkingExpectation,
}

impl Default for RigParts {
    fn default() -> Self {
        Self {
            prompt: PROMPT.to_owned(),
            tool_result: None,
            step_timeout: Duration::from_secs(5),
            thinking: ThinkingExpectation::NotExpected,
        }
    }
}

/// One agent, one thread, one harness, one model client.
pub struct Rig<M: Client + 'static = MockClient> {
    pub threads: MemoryThreads,
    pub harness: Harness<Report>,
    pub model: Arc<M>,
    pub instance: InstanceId,
    pub thread: ThreadRef,
    pub conversation: ConversationId,
    pub agent: AgentId,
    pub author: Author,
    record: Record,
    step_timeout: Duration,
    thinking: ThinkingExpectation,
}

impl Rig<MockClient> {
    /// Builds the wiring. `history` is the thread as Threads holds it before the run; the first
    /// argument gives the turns from the agent and its author.
    pub async fn new(
        model: MockClient,
        history: impl FnOnce(AgentId, &Author) -> Result<Vec<Turn>, Failure>,
    ) -> Result<Self, Failure> {
        Self::with_parts(model, RigParts::default(), history).await
    }
}

impl<M: Client + 'static> Rig<M> {
    /// Builds the wiring on any model client.
    pub async fn with_parts(
        model: M,
        parts: RigParts,
        history: impl FnOnce(AgentId, &Author) -> Result<Vec<Turn>, Failure>,
    ) -> Result<Self, Failure> {
        let threads = MemoryThreads::new();
        let agent = AgentId::from_uuid(Uuid::now_v7())?;
        let author = Author::new("Analyst")?;
        let conversation = ConversationId::from_uuid(Uuid::now_v7())?;
        seed::serve(
            &threads,
            &seed::conversation(conversation, history(agent, &author)?)?,
        )?;
        Self::build(threads, conversation, agent, author, model, parts).await
    }

    /// The wiring of `agent` on a thread that other agents share: its own Threads adapter,
    /// harness and model client.
    pub async fn on_shared(
        shared: &SharedThread,
        agent: AgentId,
        author: Author,
        model: M,
    ) -> Result<Self, Failure> {
        Self::on_shared_with(shared, agent, author, model, RigParts::default()).await
    }

    /// `on_shared` with the parts given.
    pub async fn on_shared_with(
        shared: &SharedThread,
        agent: AgentId,
        author: Author,
        model: M,
        parts: RigParts,
    ) -> Result<Self, Failure> {
        Self::build(
            shared.threads.clone(),
            shared.conversation,
            agent,
            author,
            model,
            parts,
        )
        .await
    }

    async fn build(
        threads: MemoryThreads,
        conversation: ConversationId,
        agent: AgentId,
        author: Author,
        model: M,
        parts: RigParts,
    ) -> Result<Self, Failure> {
        let thread = ThreadRef::from_uuid(conversation.as_uuid())?;
        let cell = Arc::new(OnceLock::new());
        cell.set(agent).map_err(|_| "the agent was set twice")?;
        let adapter = thread_adapter(&threads.client(), cell, author.clone()).await?;
        let record = Record::new();
        let history: Arc<dyn HarnessHistory> = adapter;
        let harness = Harness::<Report>::builder(
            history,
            Arc::new(StaticPrompt(parts.prompt)),
            Arc::new(FixedToolsPort::new(
                &record,
                vec![match parts.tool_result {
                    Some(result) => lookup_giving(result)?,
                    None => lookup()?,
                }],
            )),
        )
        .build();
        Ok(Self {
            threads,
            harness,
            model: Arc::new(model),
            instance: InstanceId::new(Uuid::now_v7())?,
            thread,
            conversation,
            agent,
            author,
            record,
            step_timeout: parts.step_timeout,
            thinking: parts.thinking,
        })
    }

    pub async fn open(&self, policy: Option<CompactionPolicy>) -> Result<(), Failure> {
        let turn = TurnRef::new(
            self.thread,
            self.agent,
            TurnId::from_uuid(Uuid::now_v7())?,
            None,
        );
        self.harness
            .open(self.instance, turn, Seed::empty(), policy)
            .await?;
        Ok(())
    }

    fn node(&self) -> Result<ReactAgent<Report>, Failure> {
        let label = AgentLabel::new("agent")?;
        let ports = Ports::new(
            Arc::new(FixedThreadPort::new(&self.record, self.thread)),
            Arc::new(MemoryAgentPort::new(&self.record).with_agent(label, self.agent)),
            self.harness.history(),
            self.harness.prompt(),
            self.harness.tools(),
        )
        .with_incoming(self.harness.incoming().ok_or("no incoming adapter")?);
        let client = self.harness.client(self.model.clone() as Arc<dyn Client>);
        let spec = ReactSpec {
            fallback: FallbackList::new(vec![ModelClient::new(client, self.thinking)])?,
            outcome: Arc::new(LastText),
            author: AuthorSource::Fixed(self.author.clone()),
        };
        let settings = Settings::new(
            StepLimit::new(20)?,
            Timeouts::new(self.step_timeout, self.step_timeout)?,
            WebAccess::Full,
        );
        Ok(ReactAgent::new("agent", ports, settings, spec))
    }

    /// Runs the ReAct node once on the open instance and gives the text of its result.
    pub async fn run(&self) -> Result<String, Failure> {
        let node = self.node()?;
        let cancel = CancelToken::new();
        let instance = node.create(cancel.view(), self.instance).await?;
        let (input, mut events) = instance.into_parts();
        input.give(Input::new(Arc::new(State::create(Report::default())?)))?;
        let event = tokio::time::timeout(self.step_timeout * 6, events.recv()).await??;
        match event {
            Event::Result(AddLine(text)) => Ok(text),
            Event::Failed(cause) => Err(format!("the node failed: {cause:?}").into()),
            Event::Refused(reason) => Err(format!("the node refused: {reason:?}").into()),
            _ => Err("the node ended without a result".into()),
        }
    }

    pub async fn close(&self) -> Closed {
        self.harness.close(self.instance, RunEnd::Completed).await
    }

    /// The compaction order call: no node runs.
    pub async fn order(&self, order: CompactOrder) -> Result<CompactionReport, Failure> {
        let context = RunContext::new(
            self.instance,
            self.thread,
            self.agent,
            self.author.clone(),
            self.conversation,
        );
        let label = AgentLabel::new("agent")?;
        Ok(self
            .harness
            .compact(
                order,
                &context,
                &label,
                &Report::default(),
                self.model.clone() as Arc<dyn Client>,
                TurnId::from_uuid(Uuid::now_v7())?,
            )
            .await)
    }
}
