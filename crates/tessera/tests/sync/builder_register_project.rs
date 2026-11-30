//! Tests of `register_project` and `register_project_over`, their layer records and removal by
//! `unregister_project`, and `copy_in_applies` on real registry files (zone integration tests).

use ::builder::registry::{
    copy_in_applies, layer_path, project_layer_of, record_path, register_project,
    unregister_project, ProjectKind, RegisterOptions,
};
use repo_state::git::temp_dir;
use std::path::Path;

fn seeded_options() -> RegisterOptions {
    RegisterOptions {
        seeded: true,
        common_dir: Some("/common/first".into()),
        seed_nonce: Some("first-nonce".into()),
        ..RegisterOptions::default()
    }
}

fn first_registration(state: &Path, root: &Path) -> ::builder::registry::RegisteredProject {
    register_project(state, root, &seeded_options()).unwrap()
}

#[test]
fn zit_s124_first_registration_writes_the_record() {
    let state = temp_dir("registry-first-state");
    let root = temp_dir("registry-first-root");
    let record = first_registration(&state, &root);
    let stored: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(record_path(&state, root.to_str().unwrap())).unwrap(),
    )
    .unwrap();
    assert_eq!(stored["root"], root.to_str().unwrap());
    assert_eq!(stored["flags"], 2);
    assert_eq!(stored["commonDir"], "/common/first");
    assert_eq!(stored["seedNonce"], "first-nonce");
    assert_eq!(stored["registeredAt"], record.registered_at);
    let timestamp = record.registered_at.as_bytes();
    assert_eq!(timestamp.len(), 24);
    for (index, byte) in timestamp.iter().enumerate() {
        match index {
            4 | 7 => assert_eq!(*byte, b'-'),
            10 => assert_eq!(*byte, b'T'),
            13 | 16 => assert_eq!(*byte, b':'),
            19 => assert_eq!(*byte, b'.'),
            23 => assert_eq!(*byte, b'Z'),
            _ => assert!(byte.is_ascii_digit()),
        }
    }
}

#[test]
fn zit_s124_empty_options_preserve_existing_registration() {
    let state = temp_dir("registry-preserve-state");
    let root = temp_dir("registry-preserve-root");
    let first = first_registration(&state, &root);
    let next = register_project(&state, &root, &RegisterOptions::default()).unwrap();
    assert_eq!(next.registered_at, first.registered_at);
    assert_eq!(next.flags, 2);
    assert_eq!(next.seed_nonce.as_deref(), Some("first-nonce"));
    assert_eq!(next.common_dir.as_deref(), Some("/common/first"));
}

#[test]
fn zit_s124_new_nonce_and_common_dir_replace_existing_values() {
    let state = temp_dir("registry-replace-state");
    let root = temp_dir("registry-replace-root");
    let first = first_registration(&state, &root);
    let next = register_project(&state, &root, &RegisterOptions {
        seeded: false,
        common_dir: Some("/common/second".into()),
        seed_nonce: Some("second-nonce".into()),
        ..RegisterOptions::default()
    }).unwrap();
    assert_eq!(next.registered_at, first.registered_at);
    assert_eq!(next.flags, 2);
    assert_eq!(next.common_dir.as_deref(), Some("/common/second"));
    assert_eq!(next.seed_nonce.as_deref(), Some("second-nonce"));
}

#[test]
fn zit_s124_registration_leaves_no_temporary_or_lock_files() {
    let state = temp_dir("registry-clean-state");
    let root = temp_dir("registry-clean-root");
    first_registration(&state, &root);
    register_project(&state, &root, &RegisterOptions::default()).unwrap();
    let entries: Vec<_> = std::fs::read_dir(state.join("projects"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(entries, vec![record_path(&state, root.to_str().unwrap())]);
}

#[test]
fn zit_s124_registration_stores_canonical_root_through_symlink() {
    let state = temp_dir("registry-symlink-state");
    let root = temp_dir("registry-symlink-root");
    let link = state.join("root-link");
    std::os::unix::fs::symlink(&root, &link).unwrap();
    let record = first_registration(&state, &link);
    assert_eq!(record.root, root.to_str().unwrap());
    let stored: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(record_path(&state, root.to_str().unwrap())).unwrap(),
    ).unwrap();
    assert_eq!(stored["root"], root.to_str().unwrap());
}

#[test]
fn zit_base_and_kind_round_trip() {
    let state = temp_dir("registry-overlay-state");
    let root = temp_dir("registry-overlay-root");
    let root_str = root.to_str().unwrap();
    let opts = RegisterOptions {
        base: Some("/a/base/path".into()),
        kind: Some(ProjectKind::Overlay),
        seed_nonce: Some("nonce".into()),
        ..RegisterOptions::default()
    };
    register_project(&state, &root, &opts).unwrap();
    let layer_file = layer_path(&state, root_str);
    let layer_json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&layer_file).unwrap()).unwrap();
    assert_eq!(layer_json, serde_json::json!({
        "root": root_str, "kind": "overlay", "base": "/a/base/path"
    }));
    let layer = project_layer_of(&state, &root).unwrap();
    assert_eq!(layer.root, root_str);
    assert_eq!(layer.kind, ProjectKind::Overlay);
    assert_eq!(layer.base, "/a/base/path");
    let record: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(record_path(&state, root_str)).unwrap(),
    ).unwrap();
    let keys: std::collections::BTreeSet<_> = record.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["root", "commonDir", "flags", "registeredAt", "seedNonce"].into_iter().collect());

    register_project(&state, &root, &RegisterOptions::default()).unwrap();
    assert_eq!(project_layer_of(&state, &root).unwrap().base, "/a/base/path");
    let layer_before = std::fs::read(&layer_file).unwrap();
    register_project(&state, &root, &RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        base: Some("/a/base/path".into()),
        ..RegisterOptions::default()
    }).unwrap();
    let layer = project_layer_of(&state, &root).unwrap();
    assert_eq!(layer.root, root_str);
    assert_eq!(layer.kind, ProjectKind::Overlay);
    assert_eq!(layer.base, "/a/base/path");
    assert_eq!(std::fs::read(&layer_file).unwrap(), layer_before);
    assert!(unregister_project(&state, &root).unwrap());
    assert!(!layer_file.exists());
    assert!(!record_path(&state, root_str).exists());
}

macro_rules! refused_overlay_change_case {
    ($case:ident, $options:expr) => {
        mod $case {
            use super::*;

            #[test]
            fn zit_base_and_kind_round_trip_refuses_change() {
                let state = temp_dir("registry-overlay-refusal-state");
                let root = temp_dir("registry-overlay-refusal-root");
                let root_str = root.to_str().unwrap();
                register_project(&state, &root, &RegisterOptions {
                    kind: Some(ProjectKind::Overlay),
                    base: Some("/a/base/path".into()),
                    ..RegisterOptions::default()
                }).unwrap();
                let layer_file = layer_path(&state, root_str);
                let record_file = record_path(&state, root_str);
                let layer_before = std::fs::read(&layer_file).unwrap();
                let record_before = std::fs::read(&record_file).unwrap();

                let result = register_project(&state, &root, &$options);
                assert!(result.is_err(), "changing an overlay's kind or base must be refused");
                let error = result.unwrap_err();
                assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
                let message = error.to_string();
                assert!(message.contains("registered as an overlay over /a/base/path"));
                assert!(!message.contains("unregister"));
                let layer = project_layer_of(&state, &root).unwrap();
                assert_eq!(layer.root, root_str);
                assert_eq!(layer.kind, ProjectKind::Overlay);
                assert_eq!(layer.base, "/a/base/path");
                assert_eq!(std::fs::read(&layer_file).unwrap(), layer_before);
                assert_eq!(std::fs::read(&record_file).unwrap(), record_before);
            }
        }
    };
}

refused_overlay_change_case!(change_base, RegisterOptions {
    base: Some("/another/base".into()),
    ..RegisterOptions::default()
});
refused_overlay_change_case!(overlay_to_index, RegisterOptions {
    kind: Some(ProjectKind::Index),
    ..RegisterOptions::default()
});

#[test]
fn zit_base_and_kind_round_trip_refuses_index_to_overlay() {
    let state = temp_dir("registry-index-refusal-state");
    let root = temp_dir("registry-index-refusal-root");
    let root_str = root.to_str().unwrap();
    register_project(&state, &root, &RegisterOptions::default()).unwrap();
    let record_file = record_path(&state, root_str);
    let record_before = std::fs::read(&record_file).unwrap();

    let result = register_project(&state, &root, &RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        base: Some("/a/base/path".into()),
        ..RegisterOptions::default()
    });
    assert!(result.is_err(), "changing an index to an overlay must be refused");
    let error = result.unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    let message = error.to_string();
    assert!(message.contains("registered as an index"));
    assert!(!message.contains("unregister"));
    assert!(project_layer_of(&state, &root).is_none());
    assert!(!layer_path(&state, root_str).exists());
    assert_eq!(std::fs::read(&record_file).unwrap(), record_before);
}

macro_rules! unreadable_layer_case {
    ($case:ident, $options:expr, $accepted:expr) => {
        mod $case {
            use super::*;

            #[test]
            fn zit_unreadable_layer_is_kept() {
                let state = temp_dir("registry-unreadable-state");
                let root = temp_dir("registry-unreadable-root");
                register_project(&state, &root, &RegisterOptions::default()).unwrap();
                let canonical = std::fs::canonicalize(&root).unwrap();
                let layer_file = layer_path(&state, canonical.to_str().unwrap());
                let record_file = record_path(&state, canonical.to_str().unwrap());
                std::fs::create_dir_all(layer_file.parent().unwrap()).unwrap();
                std::fs::write(&layer_file, "not json").unwrap();
                let layer_before = std::fs::read(&layer_file).unwrap();
                let record_before = std::fs::read(&record_file).unwrap();

                let result = register_project(&state, &root, &$options);
                if $accepted {
                    assert!(result.is_ok());
                    assert!(layer_file.exists(), "unreadable layer must be preserved");
                    assert_eq!(std::fs::read_to_string(&layer_file).unwrap(), "not json");
                    assert!(!copy_in_applies(&state, &root));
                } else {
                    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
                    assert_eq!(std::fs::read(&record_file).unwrap(), record_before);
                    assert_eq!(std::fs::read(&layer_file).unwrap(), layer_before);
                }
            }
        }
    };
}

unreadable_layer_case!(default_options, RegisterOptions::default(), true);
unreadable_layer_case!(overlay_options, RegisterOptions {
    kind: Some(ProjectKind::Overlay),
    base: Some("/a/base/path".into()),
    ..RegisterOptions::default()
}, false);

macro_rules! refused_registration_case {
    ($case:ident, $options:expr) => {
        mod $case {
            use super::*;

            #[test]
            fn zit_base_and_kind_round_trip_refuses_invalid_registration() {
                let state = temp_dir("registry-refused-state");
                let root = temp_dir("registry-refused-root");
                let error = register_project(&state, &root, &$options).unwrap_err();
                assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
                assert!(!record_path(&state, root.to_str().unwrap()).exists());
                assert!(!layer_path(&state, root.to_str().unwrap()).exists());
            }
        }
    };
}

refused_registration_case!(overlay_without_base, RegisterOptions {
    kind: Some(ProjectKind::Overlay),
    ..RegisterOptions::default()
});
refused_registration_case!(base_without_overlay, RegisterOptions {
    base: Some("/a/base/path".into()),
    ..RegisterOptions::default()
});
refused_registration_case!(index_with_base, RegisterOptions {
    kind: Some(ProjectKind::Index),
    base: Some("/a/base/path".into()),
    ..RegisterOptions::default()
});

macro_rules! copy_in_case {
    ($case:ident, $test:ident, $options:expr, $expected:expr $(, $setup:expr)?) => {
        mod $case {
            use super::*;

            #[test]
            fn $test() {
                let state = temp_dir("registry-copy-in-state");
                let root = temp_dir("registry-copy-in-root");
                if let Some(opts) = $options {
                    register_project(&state, &root, &opts).unwrap();
                }
                $(($setup)(&state, &root);)?
                assert_eq!(copy_in_applies(&state, &root), $expected);
            }
        }
    };
}

copy_in_case!(unregistered, zit_copy_in_applies_without_a_base, None::<RegisterOptions>, true);
copy_in_case!(no_base, zit_copy_in_applies_without_a_base, Some(RegisterOptions::default()), true);
copy_in_case!(
    overlay,
    zit_registered_base_refuses_copy_in,
    Some(RegisterOptions {
        base: Some("/a/base/path".into()),
        kind: Some(ProjectKind::Overlay),
        ..RegisterOptions::default()
    }),
    false
);
copy_in_case!(
    unparsable_layer,
    zit_registered_base_refuses_copy_in,
    Some(RegisterOptions::default()),
    false,
    |state: &Path, root: &Path| {
        let canonical = std::fs::canonicalize(root).unwrap();
        let file = layer_path(state, canonical.to_str().unwrap());
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "not json").unwrap();
    }
);

macro_rules! refused_base_case {
    ($case:ident, $scenario:literal, $token:literal) => {
        mod $case {
            use super::*;
            use crate::support::{git, temp_tree, write};

            #[test]
            fn zit_register_project_over_refuses_base() {
                let tree = temp_tree("register-over-refusal");
                let state = tree.root.join("state");
                let main = tree.root.join("main");
                std::fs::create_dir_all(&main).unwrap();
                git(&main, &["init", "-q"]);
                write(&main, "a.rs", "fn a() {}\n");
                git(&main, &["add", "."]);
                git(&main, &["commit", "-q", "-m", "one"]);
                let main = std::fs::canonicalize(main).unwrap();
                let vcs = ::repo_state::GitVcs::default();
                let mut previous_layer = None;
                let base = match $scenario {
                    "self" => main.clone(),
                    "missing" => std::fs::canonicalize(&tree.root).unwrap().join("gone"),
                    "other" => {
                        let other = tree.root.join("other");
                        std::fs::create_dir_all(&other).unwrap();
                        git(&other, &["init", "-q"]);
                        write(&other, "b.rs", "fn b() {}\n");
                        git(&other, &["add", "."]);
                        git(&other, &["commit", "-q", "-m", "one"]);
                        std::fs::canonicalize(other).unwrap()
                    }
                    "loop" | "damaged" => {
                        git(&main, &["worktree", "add", "-q", "--detach", "../wt", "HEAD"]);
                        let wt = std::fs::canonicalize(tree.root.join("wt")).unwrap();
                        let file = layer_path(&state, wt.to_str().unwrap());
                        if $scenario == "loop" {
                            let opts = RegisterOptions {
                                base: Some(main.to_str().unwrap().into()),
                                kind: Some(ProjectKind::Overlay),
                                ..RegisterOptions::default()
                            };
                            ::builder::registry::register_project_over(&state, &wt, &opts, &vcs).unwrap();
                        } else {
                            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                            std::fs::write(&file, "not json").unwrap();
                        }
                        previous_layer = Some((file.clone(), std::fs::read(file).unwrap()));
                        wt
                    }
                    _ => unreachable!(),
                };
                let base = base.to_str().unwrap();
                let opts = RegisterOptions {
                    base: Some(base.into()),
                    kind: Some(ProjectKind::Overlay),
                    ..RegisterOptions::default()
                };
                let error = ::builder::registry::register_project_over(&state, &main, &opts, &vcs).unwrap_err();
                assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
                let message = error.to_string();
                assert!(message.contains($token), "{message}");
                assert!(message.contains(base), "{message}");
                assert!(!message.contains("unregister"), "{message}");
                assert!(!record_path(&state, main.to_str().unwrap()).exists());
                assert!(!layer_path(&state, main.to_str().unwrap()).exists());
                if let Some((file, before)) = previous_layer {
                    assert_eq!(std::fs::read(file).unwrap(), before);
                }
            }
        }
    };
}

refused_base_case!(self_base, "self", "itself");
refused_base_case!(missing_base, "missing", "does not exist");
refused_base_case!(another_repo, "other", "not a working copy");
refused_base_case!(looping_base, "loop", "lead back");
refused_base_case!(damaged_base, "damaged", "cannot be read");

#[test]
fn zit_register_project_over_accepts_linked_worktree() {
    use crate::support::{git, temp_tree, write};

    let tree = temp_tree("register-over-accepted");
    let state = tree.root.join("state");
    let main = tree.root.join("main");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    write(&main, "a.rs", "fn a() {}\n");
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "one"]);
    git(&main, &["worktree", "add", "-q", "--detach", "../wt", "HEAD"]);
    let main = std::fs::canonicalize(main).unwrap();
    let wt = std::fs::canonicalize(tree.root.join("wt")).unwrap();
    let opts = RegisterOptions {
        base: Some(main.to_str().unwrap().into()),
        kind: Some(ProjectKind::Overlay),
        ..RegisterOptions::default()
    };
    let vcs = ::repo_state::GitVcs::default();
    ::builder::registry::register_project_over(&state, &wt, &opts, &vcs).unwrap();
    let layer = project_layer_of(&state, &wt).unwrap();
    assert_eq!(layer.kind, ProjectKind::Overlay);
    assert_eq!(layer.base, main.to_str().unwrap());
    assert!(!copy_in_applies(&state, &wt));
    let file = layer_path(&state, wt.to_str().unwrap());
    let before = std::fs::read(&file).unwrap();
    ::builder::registry::register_project_over(&state, &wt, &opts, &vcs).unwrap();
    assert_eq!(std::fs::read(file).unwrap(), before);
}
