const MANIFEST: &str = include_str!("../Cargo.toml");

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
fn the_crate_pins_the_agentic_contract_and_the_jobs_client_by_tag_and_version() {
    for (package, version) in [
        ("br-agentic-contract", "0.4.0"),
        ("br-runner-jobs-client", "0.2.0"),
    ] {
        let line = MANIFEST
            .lines()
            .find(|line| line.contains(&format!("package = \"{package}\"")))
            .unwrap_or_else(|| panic!("the dependency on {package}"));
        assert!(line.contains(&format!("version = \"{version}\"")), "{line}");
        assert!(line.contains(&format!("tag = \"{package}/v")), "{line}");
    }
}
