const MANIFEST: &str = include_str!("../Cargo.toml");
const LOCK: &str = include_str!("../../../Cargo.lock");

#[path = "../../../tests/lock_closure/mod.rs"]
mod lock_closure;

/// (package, version) of the pins that this release moved.
const PINS: &[(&str, &str)] = &[("br-agentic-harness-contract", "0.4.0")];

#[test]
fn the_manifest_pins_each_moved_dependency_by_package_and_version() {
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
fn the_dependency_graph_of_the_crate_holds_one_copy_of_each_moved_dependency_at_that_version() {
    let closure = lock_closure::closure(LOCK, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    for (package, version) in PINS {
        let copies = lock_closure::copies(&closure, package);
        assert_eq!(copies.len(), 1, "{package}: {copies:?}");
        assert_eq!(copies[0].version, *version, "{package}");
    }
}

/// (package, version) of the dependencies that the moved pins bring along.
const FOLLOWED: &[(&str, &str)] = &[
    ("br-agentic-contract", "0.5.0"),
    ("br-llm-clients-core", "0.7.0"),
];

#[test]
fn the_dependency_graph_of_the_crate_holds_one_copy_of_each_followed_dependency_at_that_version() {
    let closure = lock_closure::closure(LOCK, env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    for (package, version) in FOLLOWED {
        let copies = lock_closure::copies(&closure, package);
        assert_eq!(copies.len(), 1, "{package}: {copies:?}");
        assert_eq!(copies[0].version, *version, "{package}");
    }
}
