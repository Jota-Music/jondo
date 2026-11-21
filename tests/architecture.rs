//! The dependency rules the tree promises, checked instead of documented.
//!
//! `shared` knows nobody. A feature never reaches into another feature except
//! where `EXPECTED` says so, and that list may only shrink. A feature never
//! imports the app either: the app composes the features, so every file in
//! `EXPECTED_APP` is debt on its way out. Domain types stay free of the UI, the
//! runtime and the network.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Cross-feature edges that still exist, with the phase that removes them.
/// The test only rejects *new* edges, so removing one is always allowed.
const EXPECTED: &[(&str, &str)] = &[];

/// The music package's own layers: the domain types, the source clients and
/// the shared widgets. They sit below the features the way `shared` does, so
/// any file may import them. The features under `music/` (catalog, library,
/// player, rooms, track) stay isolated from each other.
const CORE: &[&str] = &[
    "domain", "app", "views", "cover", "discord", "spotify", "youtube",
];

/// Feature files that still reach into the app, with the phase that removes
/// them. The test only rejects *new* files, so the list may only shrink.
const EXPECTED_APP: &[&str] = &[];
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn collect(dir: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, into);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            into.push(path);
        }
    }
}

fn relative(path: &Path) -> String {
    path.strip_prefix(root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The module name right after `crate::music::` in a line.
fn name(rest: &str) -> String {
    rest.chars()
        .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
        .collect()
}

/// Every `crate::music::<name>` a file mentions, skipping comments.
fn music_targets(path: &Path) -> BTreeSet<String> {
    let Ok(text) = fs::read_to_string(path) else {
        return BTreeSet::new();
    };

    let mut found = BTreeSet::new();
    for line in text.lines() {
        let line = line.trim_start();
        if line.starts_with("//") || line.starts_with('*') || line.starts_with("/*") {
            continue;
        }

        let mut rest = line;
        while let Some(at) = rest.find("crate::music::") {
            rest = &rest[at + "crate::music::".len()..];
            let name = name(rest);
            if !name.is_empty() {
                found.insert(name);
            }
        }
    }

    found
}

/// The feature a file belongs to: the folder under `music/`, or `settings`.
/// A file in the music package's own layers belongs to no feature.
fn owner(rel: &str) -> Option<&str> {
    if let Some(rest) = rel.strip_prefix("music/") {
        let name = rest.split('/').next()?;
        return (!CORE.contains(&name)).then_some(name);
    }

    rel.starts_with("settings/").then_some("settings")
}

#[test]
fn shared_does_not_know_the_features() {
    let mut files = Vec::new();
    collect(&root().join("shared"), &mut files);

    let mut broken = Vec::new();
    for path in &files {
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };

        for (number, line) in text.lines().enumerate() {
            let line = line.trim_start();
            if line.starts_with("//") {
                continue;
            }

            for edge in ["crate::settings", "crate::app"] {
                if line.contains(edge) {
                    broken.push(format!("{}:{}: {edge}", relative(path), number + 1));
                }
            }

            // The domain is the bottom layer: reading and writing its types is
            // not knowing a feature. Anything else under music is a feature.
            if let Some(at) = line.find("crate::music::") {
                let target = name(&line[at + "crate::music::".len()..]);
                if target != "domain" {
                    broken.push(format!(
                        "{}:{}: crate::music::{target}",
                        relative(path),
                        number + 1
                    ));
                }
            }
        }
    }

    assert!(
        broken.is_empty(),
        "shared must stay below every feature:\n{}",
        broken.join("\n")
    );
}

#[test]
fn features_do_not_reach_into_other_features() {
    let mut files = Vec::new();
    collect(&root(), &mut files);

    let expected: BTreeSet<(String, String)> = EXPECTED
        .iter()
        .map(|(from, to)| (from.to_string(), to.to_string()))
        .collect();

    let mut new_edges = BTreeSet::new();
    for path in &files {
        let rel = relative(path);
        let from = owner(&rel);
        // Files in the music package's own layers are not features, but they
        // still may not reach up into one.
        let core_file = rel.starts_with("music/") && from.is_none();
        if from.is_none() && !core_file {
            continue;
        }

        for target in music_targets(path) {
            if CORE.contains(&target.as_str()) || Some(target.as_str()) == from {
                continue;
            }

            let label = from.unwrap_or("music");
            let edge = (label.to_string(), format!("music::{target}"));
            if !expected.contains(&edge) {
                new_edges.insert(format!("{rel}: {label} -> music::{target}"));
            }
        }
    }

    assert!(
        new_edges.is_empty(),
        "a feature may not import another feature. Compose it in the app instead:\n{}\n\
         known edges: {EXPECTED:?}",
        new_edges.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn domain_stays_free_of_the_ui_runtime_and_network() {
    let mut files = Vec::new();
    collect(&root(), &mut files);

    let forbidden = ["gpui", "tokio", "reqwest", "cpal", "symphonia", "rusqlite"];
    let mut broken = Vec::new();
    for path in &files {
        let rel = relative(path);
        let in_domain = rel.contains("/domain/")
            && (rel.starts_with("shared/")
                || rel.starts_with("settings/")
                || rel.starts_with("music/"));
        if !in_domain {
            continue;
        }

        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };

        for (number, line) in text.lines().enumerate() {
            let line = line.trim_start();
            if line.starts_with("//") || !line.starts_with("use ") {
                continue;
            }

            for name in forbidden {
                if line.contains(name) {
                    broken.push(format!("{}:{}: {name}", rel, number + 1));
                }
            }
        }
    }

    assert!(
        broken.is_empty(),
        "domain must not depend on ui, runtime, network or storage:\n{}",
        broken.join("\n")
    );
}

#[test]
fn app_never_reaches_into_the_views() {
    let mut files = Vec::new();
    collect(&root(), &mut files);

    let mut broken = Vec::new();
    for path in &files {
        let rel = relative(path);
        if !rel.starts_with("app/") || rel.starts_with("app/views/") {
            continue;
        }

        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };

        for (number, line) in text.lines().enumerate() {
            let line = line.trim_start();
            if line.starts_with("//") {
                continue;
            }

            // A use case runs on the app entity itself, so it may name `App`.
            // It may not reach into the widgets that paint it.
            if line.replace("views::App", "").contains("views::") {
                broken.push(format!("{}:{}: {}", rel, number + 1, line.trim()));
            }
        }
    }

    assert!(
        broken.is_empty(),
        "app is the use-case layer: the window, its handles and its widgets live in views:\n{}",
        broken.join("\n")
    );
}

#[test]
fn features_do_not_depend_on_the_app() {
    let mut files = Vec::new();
    collect(&root().join("music"), &mut files);
    collect(&root().join("settings"), &mut files);

    let expected: BTreeSet<&str> = EXPECTED_APP.iter().copied().collect();

    let mut broken = Vec::new();
    for path in &files {
        let rel = relative(path);
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };

        for (number, line) in text.lines().enumerate() {
            let line = line.trim_start();
            if line.starts_with("//") {
                continue;
            }

            if line.contains("crate::app") && !expected.contains(rel.as_str()) {
                broken.push(format!("{rel}:{}: {}", number + 1, line.trim()));
            }
        }
    }

    assert!(
        broken.is_empty(),
        "the app composes the features; a feature may not import it:\n{}\n\
         known files: {EXPECTED_APP:?}",
        broken.join("\n")
    );
}

#[test]
fn app_is_the_composition_root() {
    let mut files = Vec::new();
    collect(&root().join("app"), &mut files);
    assert!(
        files.iter().any(|path| relative(path) == "app/app/mod.rs"),
        "the app should still hold the composition root"
    );
}
