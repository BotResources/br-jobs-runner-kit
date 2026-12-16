const MANIFEST: &str = include_str!("../Cargo.toml");
const LOCK: &str = include_str!("../../../Cargo.lock");

#[path = "../../../tests/lock_closure/mod.rs"]
mod lock_closure;

/// (package, version) of the dependencies that the intent of 0.6 names.
const PINS: &[(&str, &str)] = &[
    ("br-agentic-contract", "0.5.1"),
    ("br-llm-clients-core", "0.8.0"),
    ("br-runner-jobs-client", "0.4.1"),
];

fn dependency_names() -> Vec<String> {
    MANIFEST
        .lines()
        .filter(|line| line.contains(" = ") && !line.starts_with('['))
        .filter_map(|line| line.split(" = ").next())
        .map(|name| name.trim().to_string())
        .collect()
}

#[test]
fn the_crate_depends_on_the_jobs_client_and_not_on_the_jobs_adapters() {
    let names = dependency_names();
    assert!(names.iter().any(|name| name == "br-runner-jobs-client"));
    assert!(!names.iter().any(|name| name == "br-runner-jobs"));
}

#[test]
fn the_crate_pins_the_agentic_contract_the_clients_core_and_the_jobs_client_by_tag_and_version() {
    for (package, version) in PINS {
        let line = MANIFEST
            .lines()
            .find(|line| line.contains(&format!("package = \"{package}\"")))
            .unwrap_or_else(|| panic!("the dependency on {package}"));
        assert!(line.contains(&format!("version = \"{version}\"")), "{line}");
        assert!(line.contains(&format!("tag = \"{package}/v")), "{line}");
    }
}

#[test]
fn the_dependency_graph_of_the_crate_holds_one_copy_of_each_pinned_dependency_at_that_version() {
    let closure = lock_closure::closure(LOCK, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    for (package, version) in PINS {
        let copies = lock_closure::copies(&closure, package);
        assert_eq!(copies.len(), 1, "{package}: {copies:?}");
        assert_eq!(copies[0].version, *version, "{package}");
    }
}

#[test]
fn the_dependency_graph_of_the_crate_holds_no_jobs_adapters() {
    let closure = lock_closure::closure(LOCK, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    let copies = lock_closure::copies(&closure, "br-runner-jobs");
    assert!(copies.is_empty(), "{copies:?}");
}
