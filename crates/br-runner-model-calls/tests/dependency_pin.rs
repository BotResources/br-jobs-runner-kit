//! The library builds on `br-llm-clients-core` 0.7 and
//! `br-llm-clients-common-call` 0.5, on the tag of core that
//! `br-agentic-nodes` uses, so that a runner holds one copy of the types of
//! core.

const MANIFEST: &str = include_str!("../Cargo.toml");
const LOCK: &str = include_str!("../../../Cargo.lock");

#[path = "../../../tests/lock_closure/mod.rs"]
mod lock_closure;

/// (package, version) of the pins that this release moved.
const PINS: &[(&str, &str)] = &[
    ("br-llm-clients-core", "0.7.0"),
    ("br-llm-clients-common-call", "0.5.0"),
];

/// The tag of core that `br-agentic-nodes` 0.6.0 pins.
const CORE_TAG_OF_THE_NODES: &str = "tag = \"br-llm-clients-core/v0.7.0\"";

fn pin_line(package: &str) -> &'static str {
    MANIFEST
        .lines()
        .find(|line| line.starts_with(&format!("{package} = ")))
        .unwrap_or_else(|| panic!("the dependency on {package}"))
}

#[test]
fn the_manifest_pins_each_moved_dependency_by_package_tag_and_version() {
    for (package, version) in PINS {
        let line = pin_line(package);
        assert!(line.contains(&format!("package = \"{package}\"")), "{line}");
        assert!(line.contains(&format!("version = \"{version}\"")), "{line}");
        assert!(
            line.contains(&format!("tag = \"{package}/v{version}\"")),
            "{line}"
        );
    }
}

#[test]
fn the_core_is_pinned_on_the_tag_that_the_nodes_use() {
    assert!(
        pin_line("br-llm-clients-core").contains(CORE_TAG_OF_THE_NODES),
        "{}",
        pin_line("br-llm-clients-core")
    );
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
