//! Reads `Cargo.lock` and answers which versions of a package the dependency
//! closure of one crate holds. A crate of the workspace that is not a
//! dependency of it (an example crate, a sibling) does not count.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    pub name: String,
    pub version: String,
    pub source: Option<String>,
    dependencies: Vec<String>,
}

pub fn entries(lock: &str) -> Vec<Entry> {
    lock.split("[[package]]\n").filter_map(entry_of).collect()
}

fn entry_of(block: &str) -> Option<Entry> {
    let field = |key: &str| {
        let prefix = format!("{key} = \"");
        block
            .lines()
            .find_map(|line| line.strip_prefix(&prefix)?.strip_suffix('"'))
            .map(str::to_owned)
    };
    let dependencies = block
        .lines()
        .skip_while(|line| !line.starts_with("dependencies = ["))
        .skip(1)
        .take_while(|line| *line != "]")
        .filter_map(|line| line.trim().strip_prefix('"')?.strip_suffix("\","))
        .map(str::to_owned)
        .collect();
    Some(Entry {
        name: field("name")?,
        version: field("version")?,
        source: field("source"),
        dependencies,
    })
}

/// The entry of the crate and everything it reaches, itself included.
pub fn closure(lock: &str, name: &str, version: &str) -> Vec<Entry> {
    let all = entries(lock);
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut open = vec![(name.to_owned(), version.to_owned())];
    let mut out = Vec::new();
    while let Some((name, version)) = open.pop() {
        if !seen.insert((name.clone(), version.clone())) {
            continue;
        }
        let Some(entry) = all
            .iter()
            .find(|entry| entry.name == name && entry.version == version)
        else {
            continue;
        };
        for dependency in &entry.dependencies {
            let mut parts = dependency.split(' ');
            let target = parts.next().unwrap_or_default();
            let wanted = parts.next();
            for candidate in all.iter().filter(|candidate| candidate.name == target) {
                if wanted.is_none_or(|wanted| wanted == candidate.version) {
                    open.push((candidate.name.clone(), candidate.version.clone()));
                }
            }
        }
        out.push(entry.clone());
    }
    out
}

pub fn copies<'a>(closure: &'a [Entry], name: &str) -> Vec<&'a Entry> {
    closure.iter().filter(|entry| entry.name == name).collect()
}
