//! Project registry operations against real record files and canonical project roots.

use std::fs;
use std::path::Path;

use ::builder::registry::{
    list_registered_projects, pin_project, record_path, register_project, registered_project_of,
    registry_dir, unpin_project, unregister_project, RegisterOptions,
};
use crate::support::temp_tree;

fn root_string(root: &Path) -> String {
    fs::canonicalize(root).unwrap().to_string_lossy().into_owned()
}

fn write_hand_record(state: &Path, root: &Path, flags: u32) -> Vec<u8> {
    let canonical = root_string(root);
    let text = format!(
        "{{ \"root\": {}, \"commonDir\": \"/repo.git\", \"flags\": {flags}, \"registeredAt\": \"2001-02-03T04:05:06Z\", \"seedNonce\": \"seed-a\" }}\n\n",
        serde_json::to_string(&canonical).unwrap()
    );
    fs::create_dir_all(registry_dir(state)).unwrap();
    fs::write(record_path(state, &canonical), &text).unwrap();
    text.into_bytes()
}

#[test]
fn zit_register_pin_unpin_list_and_remove_round_trip() {
    let tree = temp_tree("registry-round-trip");
    let state = &tree.root;
    let alpha = state.join("alpha");
    let beta = state.join("beta");
    fs::create_dir_all(&alpha).unwrap();
    fs::create_dir_all(&beta).unwrap();
    fs::write(alpha.join("keep"), "project data").unwrap();
    let first = register_project(state, &alpha, &RegisterOptions {
        common_dir: Some("/repo.git".into()), ..Default::default()
    }).unwrap();
    assert_eq!(first.flags, 0);
    assert_eq!(registered_project_of(state, &alpha), Some(first.clone()));

    let pinned = pin_project(state, &alpha).unwrap();
    assert_eq!(pinned.flags, 1);
    assert_eq!(pinned.common_dir.as_deref(), Some("/repo.git"));
    assert_eq!(pinned.registered_at, first.registered_at);
    assert_eq!(registered_project_of(state, &alpha), Some(pinned));

    let beta_record = pin_project(state, &beta).unwrap();
    assert_eq!(beta_record.root, root_string(&beta));
    assert_eq!(beta_record.flags, 1);
    assert_eq!(beta_record.common_dir, None);
    assert_eq!(beta_record.seed_nonce, None);
    assert!(regex::Regex::new(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z$").unwrap().is_match(&beta_record.registered_at));
    assert_eq!(list_registered_projects(state).iter().map(|p| p.root.as_str()).collect::<Vec<_>>(),
        [root_string(&alpha), root_string(&beta)]);

    let unpinned = unpin_project(state, &alpha).unwrap().unwrap();
    assert_eq!(unpinned.flags, 0);
    assert_eq!(unpinned.common_dir.as_deref(), Some("/repo.git"));
    assert_eq!(registered_project_of(state, &alpha), Some(unpinned));
    assert!(unregister_project(state, &alpha).unwrap());
    assert!(!unregister_project(state, &alpha).unwrap());
    assert_eq!(registered_project_of(state, &alpha), None);
    assert_eq!(fs::read_to_string(alpha.join("keep")).unwrap(), "project data");
    assert_eq!(registered_project_of(state, &beta), Some(beta_record.clone()));
    assert_eq!(list_registered_projects(state), vec![beta_record]);
}

#[test]
fn zit_reregister_preserves_set_bits_and_registration_time() {
    let tree = temp_tree("registry-reregister");
    let first = pin_project(&tree.root, &tree.root).unwrap();
    let again = register_project(&tree.root, &tree.root, &RegisterOptions::default()).unwrap();
    assert_eq!(again.flags, 1);
    assert_eq!(again.registered_at, first.registered_at);
    let seeded = register_project(&tree.root, &tree.root, &RegisterOptions {
        seeded: true, ..Default::default()
    }).unwrap();
    assert_eq!(seeded.flags, 3);
    let again = register_project(&tree.root, &tree.root, &RegisterOptions::default()).unwrap();
    assert_eq!(again.flags, 3);
    assert_eq!(again.registered_at, first.registered_at);
    assert_eq!(unpin_project(&tree.root, &tree.root).unwrap().unwrap().flags, 2);
    assert_eq!(list_registered_projects(&tree.root).len(), 1);
}

#[test]
fn zit_nonce_replacement_and_pin_unpin_preservation() {
    let tree = temp_tree("registry-nonce");
    let state = &tree.root;
    assert_eq!(register_project(state, state, &RegisterOptions::default()).unwrap().seed_nonce, None);
    let seeded = RegisterOptions { seeded: true, seed_nonce: Some("aaaa".into()), ..Default::default() };
    assert_eq!(register_project(state, state, &seeded).unwrap().seed_nonce.as_deref(), Some("aaaa"));
    let common = RegisterOptions { common_dir: Some("/some/common".into()), ..Default::default() };
    assert_eq!(register_project(state, state, &common).unwrap().seed_nonce.as_deref(), Some("aaaa"));
    let pinned = pin_project(state, state).unwrap();
    assert_eq!(pinned.flags, 3);
    assert_eq!(pinned.common_dir.as_deref(), Some("/some/common"));
    assert_eq!(pinned.seed_nonce.as_deref(), Some("aaaa"));
    let unpinned = unpin_project(state, state).unwrap().unwrap();
    assert_eq!(unpinned.flags, 2);
    assert_eq!(unpinned.common_dir.as_deref(), Some("/some/common"));
    assert_eq!(unpinned.seed_nonce.as_deref(), Some("aaaa"));
    assert_eq!(unpinned.registered_at, pinned.registered_at);
    let replacement = RegisterOptions { seeded: true, seed_nonce: Some("bbbb".into()), ..Default::default() };
    assert_eq!(register_project(state, state, &replacement).unwrap().seed_nonce.as_deref(), Some("bbbb"));
    assert_eq!(registered_project_of(state, state).unwrap().seed_nonce.as_deref(), Some("bbbb"));
}

#[test]
fn zit_listing_accepts_absent_nonce_and_skips_invalid_records() {
    let tree = temp_tree("registry-list-invalid");
    let state = &tree.root;
    let dir = registry_dir(state);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("valid.json"), r#"{"root":"/valid","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z"}"#).unwrap();
    fs::write(dir.join("bad-nonce.json"), r#"{"root":"/bad-nonce","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z","seedNonce":42}"#).unwrap();
    fs::write(dir.join("null-nonce.json"), r#"{"root":"/null-nonce","commonDir":null,"flags":2,"registeredAt":"2001-02-03T04:05:06Z","seedNonce":null}"#).unwrap();
    fs::write(dir.join("missing-common.json"), r#"{"root":"/missing-common","flags":2,"registeredAt":"2001-02-03T04:05:06Z"}"#).unwrap();
    fs::write(dir.join("bad-json.json"), "{").unwrap();
    let records = list_registered_projects(state);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].root, "/valid");
    assert_eq!(records[0].flags, 2);
    assert_eq!(records[0].seed_nonce, None);
    assert_eq!(records[0].common_dir, None);
}

#[test]
fn zit_listing_missing_or_unreadable_directory_is_empty() {
    let tree = temp_tree("registry-list-missing");
    assert!(list_registered_projects(&tree.root).is_empty());
    fs::write(registry_dir(&tree.root), "not a directory").unwrap();
    assert!(list_registered_projects(&tree.root).is_empty());
}

#[test]
fn zit_listing_ignores_non_json_and_sorts_by_root() {
    let tree = temp_tree("registry-list-order");
    let dir = registry_dir(&tree.root);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("a.json"), r#"{"root":"/zeta","commonDir":null,"flags":0,"registeredAt":"x"}"#).unwrap();
    fs::write(dir.join("z.json"), r#"{"root":"/alpha","commonDir":null,"flags":0,"registeredAt":"x"}"#).unwrap();
    fs::write(dir.join("ignored.lock"), r#"{"root":"/aardvark","commonDir":null,"flags":0,"registeredAt":"x"}"#).unwrap();
    assert_eq!(list_registered_projects(&tree.root).iter().map(|p| p.root.as_str()).collect::<Vec<_>>(), ["/alpha", "/zeta"]);
}

#[test]
fn zit_pinning_already_pinned_record_leaves_bytes_untouched() {
    let tree = temp_tree("registry-pin-unchanged");
    let bytes = write_hand_record(&tree.root, &tree.root, 7);
    let rec = pin_project(&tree.root, &tree.root).unwrap();
    assert_eq!(rec.flags, 7);
    assert_eq!(rec.common_dir.as_deref(), Some("/repo.git"));
    assert_eq!(rec.seed_nonce.as_deref(), Some("seed-a"));
    assert_eq!(rec.registered_at, "2001-02-03T04:05:06Z");
    assert_eq!(fs::read(record_path(&tree.root, &root_string(&tree.root))).unwrap(), bytes);
}

#[test]
fn zit_unpinning_unpinned_record_leaves_bytes_untouched() {
    let tree = temp_tree("registry-unpin-unchanged");
    let bytes = write_hand_record(&tree.root, &tree.root, 6);
    let rec = unpin_project(&tree.root, &tree.root).unwrap().unwrap();
    assert_eq!(rec.flags, 6);
    assert_eq!(rec.common_dir.as_deref(), Some("/repo.git"));
    assert_eq!(rec.seed_nonce.as_deref(), Some("seed-a"));
    assert_eq!(rec.registered_at, "2001-02-03T04:05:06Z");
    assert_eq!(fs::read(record_path(&tree.root, &root_string(&tree.root))).unwrap(), bytes);
}

#[test]
fn zit_pin_and_unpin_preserve_other_bits_and_fields() {
    let tree = temp_tree("registry-preserve-fields");
    write_hand_record(&tree.root, &tree.root, 6);
    let pinned = pin_project(&tree.root, &tree.root).unwrap();
    assert_eq!(pinned.flags, 7);
    assert_eq!(pinned.common_dir.as_deref(), Some("/repo.git"));
    assert_eq!(pinned.seed_nonce.as_deref(), Some("seed-a"));
    assert_eq!(pinned.registered_at, "2001-02-03T04:05:06Z");
    let unpinned = unpin_project(&tree.root, &tree.root).unwrap().unwrap();
    assert_eq!(unpinned.flags, 6);
    assert_eq!(unpinned.common_dir.as_deref(), Some("/repo.git"));
    assert_eq!(unpinned.seed_nonce.as_deref(), Some("seed-a"));
    assert_eq!(unpinned.registered_at, "2001-02-03T04:05:06Z");
    assert_eq!(registered_project_of(&tree.root, &tree.root), Some(unpinned));
}

#[test]
fn zit_unpin_missing_or_invalid_record_returns_none() {
    let tree = temp_tree("registry-unpin-missing");
    assert_eq!(unpin_project(&tree.root, &tree.root).unwrap(), None);
    let path = record_path(&tree.root, &root_string(&tree.root));
    fs::create_dir_all(registry_dir(&tree.root)).unwrap();
    fs::write(&path, "not json").unwrap();
    assert_eq!(unpin_project(&tree.root, &tree.root).unwrap(), None);
    assert_eq!(fs::read_to_string(&path).unwrap(), "not json");
    fs::write(&path, r#"{"root":"/another-root","commonDir":null,"flags":1,"registeredAt":"x"}"#).unwrap();
    assert_eq!(unpin_project(&tree.root, &tree.root).unwrap(), None);
}

#[test]
fn zit_unregister_propagates_error_for_directory_at_record_path() {
    let tree = temp_tree("registry-remove-directory");
    let path = record_path(&tree.root, &root_string(&tree.root));
    fs::create_dir_all(&path).unwrap();
    assert!(unregister_project(&tree.root, &tree.root).is_err());
    assert!(path.is_dir());
}

#[cfg(unix)]
#[test]
fn zit_symlink_and_canonical_spelling_share_one_record() {
    let tree = temp_tree("registry-symlink");
    let root = tree.root.join("project");
    let link = tree.root.join("alias");
    fs::create_dir(&root).unwrap();
    std::os::unix::fs::symlink(&root, &link).unwrap();
    let pinned = pin_project(&tree.root, &link).unwrap();
    assert_eq!(pinned.root, root_string(&root));
    assert_eq!(pinned.flags, 1);
    assert_eq!(registered_project_of(&tree.root, &root), Some(pinned));
    assert_eq!(unpin_project(&tree.root, &link).unwrap().unwrap().flags, 0);
    assert_eq!(registered_project_of(&tree.root, &root).unwrap().flags, 0);
    assert_eq!(list_registered_projects(&tree.root).len(), 1);
    assert!(unregister_project(&tree.root, &link).unwrap());
    assert_eq!(registered_project_of(&tree.root, &root), None);
    assert!(root.is_dir());
}
