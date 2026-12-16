mod support;

#[path = "../../../tests/lock_closure/mod.rs"]
mod lock_closure;

use std::sync::Arc;

use br_agentic_contract::{PortError, PortFuture};
use br_graph_contract::InstanceId;
use br_runner_jobs_client::{AgentBook, BookLookup, BookedAgent, JobsClient, QueueObserver, Work};
use br_runner_toolkit::{InstanceEnded, InstanceLookup, RunStartInput, RunnerBuilder, Settings};

const MANIFEST: &str = include_str!("../Cargo.toml");
const LOCK: &str = include_str!("../../../Cargo.lock");

fn section(name: &str) -> &'static str {
    let header = format!("[{name}]");
    let start = MANIFEST.find(&header).expect("the section") + header.len();
    let rest = &MANIFEST[start..];
    rest.split("\n[").next().expect("the section body")
}

#[test]
fn given_the_manifest_when_the_normal_dependencies_are_read_then_the_jobs_client_is_there_and_the_adapter_library_is_not()
 {
    let normal = section("dependencies");
    assert!(normal.contains("br-runner-jobs-client"));
    assert!(!normal.contains("br-runner-jobs ="));
    assert!(!normal.contains("package = \"br-runner-jobs\""));
    let contract = normal
        .lines()
        .find(|line| line.contains("package = \"br-agentic-contract\""))
        .expect("the agentic contract");
    assert!(
        contract.contains("tag = \"br-agentic-contract/v"),
        "{contract}"
    );
    assert!(contract.contains("version = \"0.5.1\""), "{contract}");
}

#[test]
fn given_the_manifest_when_the_dev_dependencies_are_read_then_the_adapter_library_is_there_with_its_own_tag()
 {
    let dev = section("dev-dependencies");
    assert!(dev.contains("package = \"br-runner-jobs\""));
    let jobs = dev
        .lines()
        .find(|line| line.contains("package = \"br-runner-jobs\""))
        .expect("the adapter library");
    assert!(jobs.contains("tag = \"br-runner-jobs/v"), "{jobs}");
    assert!(jobs.contains("tag = \"br-runner-jobs/v0.8.1\""), "{jobs}");
    assert!(jobs.contains("version = \"0.8.1\""), "{jobs}");
    assert!(dev.contains("features = [\"test-double\"]"));
}

fn work_of<F: br_graph_contract::Fields>(input: &RunStartInput<F>) -> &Arc<Work> {
    &input.work
}

#[test]
fn given_the_public_builders_when_they_are_made_then_they_take_the_types_of_the_jobs_client() {
    let _: fn(JobsClient, Settings) -> RunnerBuilder = RunnerBuilder::new;
    let _: fn(RunnerBuilder, Arc<dyn QueueObserver>) -> RunnerBuilder =
        RunnerBuilder::with_queue_observer;
    let _: fn(&InstanceLookup) -> Arc<dyn BookLookup> = InstanceLookup::book_lookup;
    let _: fn(&InstanceEnded) -> &Vec<BookedAgent> = |ended| &ended.agents;
    let _ = work_of::<support::Flow>;
}

#[test]
fn given_the_manifest_when_the_jobs_client_is_read_then_both_sections_pin_0_4_0_by_tag() {
    let lines: Vec<&str> = MANIFEST
        .lines()
        .filter(|line| line.contains("package = \"br-runner-jobs-client\""))
        .collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for line in lines {
        assert!(
            line.contains("tag = \"br-runner-jobs-client/v0.4.1\""),
            "{line}"
        );
        assert!(line.contains("version = \"0.4.1\""), "{line}");
    }
}

/// (package, version) of the libraries whose types the toolkit names or that
/// these follow: one copy of each in the dependency graph of the crate.
const ONE_COPY: &[(&str, &str)] = &[
    ("br-runner-jobs-client", "0.4.1"),
    ("br-agentic-contract", "0.5.1"),
    ("br-llm-clients-core", "0.8.0"),
    ("br-runner-jobs", "0.8.1"),
];

#[test]
fn given_the_lock_when_the_graph_of_the_crate_is_read_then_it_holds_one_copy_of_each_followed_library()
 {
    let closure = lock_closure::closure(LOCK, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    for (package, version) in ONE_COPY {
        let copies = lock_closure::copies(&closure, package);
        assert_eq!(copies.len(), 1, "{package}: {copies:?}");
        assert_eq!(copies[0].version, *version, "{package}");
    }
}

/// The book of the lookup seam as the instance lookup implements it: its
/// error is the `PortError` of `br-agentic-contract`.
type BookOfTheLookup =
    for<'a> fn(&'a InstanceLookup, InstanceId) -> PortFuture<'a, Result<Arc<AgentBook>, PortError>>;

#[test]
fn given_the_instance_lookup_when_it_is_a_book_lookup_then_its_error_is_the_port_error_of_the_agentic_contract()
 {
    let _: BookOfTheLookup = <InstanceLookup as BookLookup>::book;
}
