const LOCK: &str = include_str!("../../../Cargo.lock");

#[path = "../../../tests/lock_closure/mod.rs"]
mod lock_closure;

#[test]
fn the_keeper_and_the_adapter_it_imports_share_one_copy_of_the_harness_contract_0_3_0() {
    let closure = lock_closure::closure(LOCK, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    for (package, version) in [
        ("br-agentic-harness-contract", "0.3.0"),
        ("br-runner-sandbox", "0.2.0"),
    ] {
        let copies = lock_closure::copies(&closure, package);
        assert_eq!(copies.len(), 1, "{package}: {copies:?}");
        assert_eq!(copies[0].version, version, "{package}");
    }
}
