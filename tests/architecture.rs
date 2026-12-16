//! Check Rust paths, including grouped imports and reexports, before macro expansion.
use std::fs;
use std::path::Path;
use syn::visit::{self, Visit};
use syn::{ItemUse, UseTree};

const CONCEPTS: &[&str] = &["catalog", "library", "player", "rooms", "settings"];

struct Dependencies<'a> {
    owner: &'a str,
    layer: &'a str,
    module: Vec<String>,
    errors: Vec<String>,
}

impl Dependencies<'_> {
    fn check(&mut self, path: &[String]) {
        let Some(first) = path.first() else { return };
        let mut target = self.module.clone();
        let mut parts = path.iter().peekable();
        match first.as_str() {
            "crate" => {
                target.clear();
                parts.next();
            }
            "self" => {
                parts.next();
            }
            "super" => {
                while parts.next_if(|s| s.as_str() == "super").is_some() {
                    target.pop();
                }
            }
            _ => {
                if self.owner != "shared"
                    && matches!(
                        first.as_str(),
                        "gpui"
                            | "gpui_kit"
                            | "gpui_fast"
                            | "gpui_pre"
                            | "tokio"
                            | "reqwest"
                            | "rusqlite"
                            | "cpal"
                            | "librespot_core"
                    )
                {
                    self.errors.push(path.join("::"));
                }
                return;
            }
        }
        target.extend(parts.cloned());
        let Some(root) = target.first().map(String::as_str) else {
            return;
        };
        let layer = target.get(1).map(String::as_str);
        let allowed = if self.owner == "shared" {
            root == "shared"
        } else if root == "shared" {
            layer == Some("kernel")
        } else if root == self.owner {
            layer == Some("domain") || (self.layer == "app" && layer == Some("app"))
        } else {
            CONCEPTS.contains(&root) && layer == Some("domain")
        };
        if !allowed {
            self.errors.push(target.join("::"));
        }
    }

    fn import(&mut self, prefix: &mut Vec<String>, tree: &UseTree) {
        match tree {
            UseTree::Group(group) => {
                for item in &group.items {
                    self.import(prefix, item);
                }
            }
            UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.import(prefix, &path.tree);
                prefix.pop();
            }
            leaf => {
                let mut path = prefix.clone();
                match leaf {
                    UseTree::Name(name) => path.push(name.ident.to_string()),
                    UseTree::Rename(name) => path.push(name.ident.to_string()),
                    _ => {}
                }
                self.check(&path);
            }
        }
    }
}

impl<'ast> Visit<'ast> for Dependencies<'_> {
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        self.import(&mut Vec::new(), &item.tree);
    }

    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.module.push(item.ident.to_string());
        visit::visit_item_mod(self, item);
        self.module.pop();
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        self.check(
            &path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect::<Vec<_>>(),
        );
        visit::visit_path(self, path);
    }
}

fn inspect(root: &Path, dir: &Path) -> usize {
    let mut count = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            count += inspect(root, &path);
            continue;
        }
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let rel = path.strip_prefix(root).unwrap().with_extension("");
        let mut module: Vec<_> = rel.iter().map(|s| s.to_str().unwrap().to_owned()).collect();
        if module.last().unwrap() == "mod" {
            module.pop();
        }
        let owner = module[0].clone();
        let layer = module.get(1).cloned().unwrap_or_default();
        let mut deps = Dependencies {
            owner: &owner,
            layer: &layer,
            module,
            errors: vec![],
        };
        let file = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
        deps.visit_file(&file);
        assert!(
            deps.errors.is_empty(),
            "{} imports {:?}",
            path.display(),
            deps.errors
        );
        count += 1;
    }
    count
}

#[test]
fn concepts_have_three_layers_and_independent_cores() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib = fs::read_to_string(root.join("lib.rs")).unwrap();
    for concept in CONCEPTS {
        assert!(lib.contains(&format!("pub mod {concept};")));
        let dir = root.join(concept);
        let module = fs::read_to_string(dir.join("mod.rs")).unwrap();
        for layer in ["domain", "app", "views"] {
            assert!(module.contains(&format!("mod {layer};")));
            assert!(dir.join(layer).join("mod.rs").is_file());
            if layer != "views" {
                assert!(inspect(&root, &dir.join(layer)) > 0);
            }
        }
    }
    assert!(inspect(&root, &root.join("shared")) > 0);
    assert!(root.join("shell/views/root/mod.rs").is_file());
    assert!(!root.join("app").exists() && !root.join("music").exists());
}

#[test]
fn imports_cannot_hide_in_groups_or_relative_reexports() {
    let mut deps = Dependencies {
        owner: "player",
        layer: "app",
        module: vec!["player".into(), "app".into()],
        errors: vec![],
    };
    deps.visit_file(&syn::parse_quote! {
        use crate::{catalog::domain::Song, shell::views::App};
        pub use super::views::player as widget;
        fn load(_: &gpui::App) {}
    });
    assert_eq!(
        deps.errors,
        ["shell::views::App", "player::views::player", "gpui::App"]
    );
}
