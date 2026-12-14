const MANIFEST: &str = include_str!("../Cargo.toml");
const LOCK: &str = include_str!("../../../Cargo.lock");

#[path = "../../../tests/lock_closure/mod.rs"]
mod lock_closure;

#[test]
fn the_manifest_pins_the_jobs_client_0_4_0_by_tag_in_both_sections() {
    let lines: Vec<&str> = MANIFEST
        .lines()
        .filter(|line| line.contains("package = \"br-runner-jobs-client\""))
        .collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for line in lines {
        assert!(line.contains("version = \"0.4.0\""), "{line}");
        assert!(
            line.contains("tag = \"br-runner-jobs-client/v0.4.0\""),
            "{line}"
        );
    }
}

#[test]
fn the_dependency_graph_of_the_crate_holds_one_copy_of_each_contract_of_the_wave() {
    let closure = lock_closure::closure(LOCK, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    for (package, version) in [
        ("br-agentic-contract", "0.5.0"),
        ("br-llm-clients-core", "0.7.0"),
        ("br-llm-messages", "2.2.0"),
        ("br-runner-jobs-client", "0.4.0"),
    ] {
        let copies = lock_closure::copies(&closure, package);
        assert_eq!(copies.len(), 1, "{package}: {copies:?}");
        assert_eq!(copies[0].version, version, "{package}");
    }
}
