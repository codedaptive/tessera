use ::repo_state::Git;
use ::repo_state::GitAnswer;

use crate::support::{git, temp_tree, PatientGit};

#[test]
fn patient_git_answers_a_real_rev_parse_with_the_top_level() {
    let tree = temp_tree("patient-git");
    git(&tree.root, &["init", "-q"]);
    let args = ["rev-parse", "--show-toplevel"];
    let answer = PatientGit.run(&tree.root, &args);
    assert_eq!(answer, GitAnswer::Ok(tree.root.display().to_string()));
}

#[test]
fn scratch_tree_is_removed_with_nested_contents_on_drop() {
    let path;
    {
        let tree = temp_tree("cleanup-drop");
        path = tree.root.clone();
        std::fs::create_dir_all(path.join("nested")).unwrap();
        std::fs::write(path.join("nested/data"), "owned").unwrap();
        assert!(path.join("nested/data").is_file());
    }
    assert!(!path.exists(), "scratch tree remains: {}", path.display());
}

#[test]
fn scratch_tree_is_removed_on_unwind() {
    let (send, take) = std::sync::mpsc::channel();
    let outcome = std::panic::catch_unwind(move || {
        let tree = temp_tree("cleanup-panic");
        send.send(tree.root.clone()).unwrap();
        std::fs::write(tree.root.join("data"), "owned").unwrap();
        panic!("exercise scratch cleanup");
    });
    assert!(outcome.is_err());
    assert!(!take.recv().unwrap().exists());
}

#[test]
fn git_global_config_is_empty_without_an_owned_scratch_file() {
    let tree = temp_tree("cleanup-gitconfig");
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    assert_eq!(std::env::var_os("GIT_CONFIG_GLOBAL").unwrap(), null);
    assert!(git(&tree.root, &["config", "--global", "--list"]).is_empty());
}
