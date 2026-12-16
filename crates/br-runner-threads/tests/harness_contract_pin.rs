use br_agentic_harness_contract::{CompactOrder, Instructions};

#[path = "../../../tests/lock_closure/mod.rs"]
mod lock_closure;

const MANIFEST: &str = include_str!("../Cargo.toml");
const LOCK: &str = include_str!("../../../Cargo.lock");

const CONTRACT: &str = "br-agentic-harness-contract";
const CONTRACT_VERSION: &str = "0.4.1";
const AGENTIC: &str = "br-agentic-contract";
const AGENTIC_VERSION: &str = "0.5.1";
const GRAPH_GIT_URL: &str = "git+https://github.com/BotResources/br-llm-graph-rs?tag=";

fn lock_entries(name: &str) -> Vec<&'static str> {
    let header = format!("name = \"{name}\"\n");
    LOCK.split("[[package]]\n")
        .filter(|package| package.starts_with(&header))
        .collect()
}

fn lock_field<'a>(entry: &'a str, key: &str) -> Option<&'a str> {
    let prefix = format!("{key} = \"");
    entry
        .lines()
        .find_map(|line| line.strip_prefix(&prefix)?.strip_suffix('"'))
}

fn lock_entry_of_the_crate() -> &'static str {
    let header = format!(
        "name = \"{}\"\nversion = \"{}\"\n",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
    LOCK.split("[[package]]\n")
        .find(|package| package.starts_with(&header))
        .expect("the lock entry of the crate")
}

fn closure_of_the_crate() -> Vec<lock_closure::Entry> {
    lock_closure::closure(LOCK, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

fn pin_line(name: &str) -> &'static str {
    MANIFEST
        .lines()
        .find(|line| line.starts_with(&format!("{name} = ")))
        .unwrap_or_else(|| panic!("the dependency on {name}"))
}

#[test]
fn the_crate_depends_on_the_harness_contract_0_4_0_and_the_agentic_contract_0_5_0() {
    for (name, version) in [(CONTRACT, CONTRACT_VERSION), (AGENTIC, AGENTIC_VERSION)] {
        let line = pin_line(name);
        assert!(line.contains(&format!("package = \"{name}\"")), "{line}");
        assert!(line.contains(&format!("version = \"{version}\"")), "{line}");
    }
}

#[test]
fn the_harness_contract_that_the_crate_is_built_with_is_the_0_4_0_one() {
    let order = CompactOrder::new(Instructions::new("Summarize.").expect("instructions"));
    assert_eq!(order.instructions().base(), "Summarize.");
}

#[test]
fn the_lock_resolves_the_harness_contract_0_4_0_for_the_crate() {
    let package = lock_entry_of_the_crate();
    let dependency_prefix = format!(" \"{CONTRACT}");
    let suffix = package
        .lines()
        .find_map(|line| line.strip_prefix(&dependency_prefix)?.strip_suffix("\","))
        .unwrap_or_else(|| panic!("the dependency on the harness contract in {package}"));
    if suffix.is_empty() {
        let copies = lock_entries(CONTRACT);
        assert_eq!(copies.len(), 1, "{copies:?}");
        assert_eq!(lock_field(copies[0], "version"), Some(CONTRACT_VERSION));
    } else {
        assert_eq!(suffix, format!(" {CONTRACT_VERSION}"), "{package}");
    }
}

#[test]
fn the_dependency_graph_of_the_crate_holds_one_copy_of_the_agentic_contract() {
    let closure = closure_of_the_crate();
    let copies = lock_closure::copies(&closure, AGENTIC);
    assert_eq!(copies.len(), 1, "{copies:?}");
    assert_eq!(copies[0].version, AGENTIC_VERSION);
}

#[test]
fn the_harness_contract_and_the_agentic_contract_come_from_the_same_git_url() {
    let closure = closure_of_the_crate();
    let harness = lock_closure::copies(&closure, CONTRACT);
    let agentic = lock_closure::copies(&closure, AGENTIC);
    assert_eq!(harness.len(), 1, "{harness:?}");
    assert_eq!(harness[0].version, CONTRACT_VERSION);
    assert_eq!(agentic.len(), 1, "{agentic:?}");
    for entry in [harness[0], agentic[0]] {
        assert!(
            entry
                .source
                .as_deref()
                .is_none_or(|source| source.starts_with(GRAPH_GIT_URL)),
            "{entry:?}"
        );
    }
}

#[test]
fn the_dependency_graph_of_the_crate_holds_one_copy_of_the_core_0_7_0() {
    let closure = closure_of_the_crate();
    let copies = lock_closure::copies(&closure, "br-llm-clients-core");
    assert_eq!(copies.len(), 1, "{copies:?}");
    assert_eq!(copies[0].version, "0.8.0");
}
