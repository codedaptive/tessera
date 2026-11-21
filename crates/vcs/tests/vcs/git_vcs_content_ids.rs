//! `GitVcs` against real git, question 11: what the working tree holds at each path asked. Expected ids are
//! written out by hand or come from plain `git hash-object` on the same bytes (`init_repo`: README.md and
//! src/deep/sub/leaf.ts).

use std::fs;
use std::path::Path;

use shared::test_repo::{init_repo, TempDir};
use vcs::{GitVcs, PathContent, Vcs, VcsError};

use crate::git_fixture::git_out;

/// The blob id plain git gives `bytes`, from a file outside the repository under test.
fn oracle_id(scratch: &Path, bytes: &[u8]) -> PathContent {
    let file = scratch.join("oracle");
    fs::write(&file, bytes).unwrap();
    PathContent::Id(git_out(scratch, &["hash-object", "oracle"]))
}

fn ids(dir: &Path, paths: &[&str]) -> Result<Vec<PathContent>, VcsError> {
    let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
    GitVcs::default().content_ids(dir, &paths)
}

#[test]
fn content_ids_of_a_file_is_its_blob_id() {
    let tmp = TempDir::new("vcs-content-hello");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("hello.txt"), "hello\n").unwrap();
    let hello = PathContent::Id("ce013625030ba8dba906f756967f9e9ca394464a".into());
    assert_eq!(ids(&repo, &["hello.txt"]), Ok(vec![hello]));
}

#[test]
fn content_ids_of_a_modified_tracked_file_matches_plain_git() {
    let tmp = TempDir::new("vcs-content-modified");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("README.md"), "# changed\n").unwrap();
    let expected = PathContent::Id(git_out(&repo, &["hash-object", "README.md"]));
    assert_eq!(ids(&repo, &["README.md"]), Ok(vec![expected]));
}

#[test]
fn content_ids_of_a_deleted_path_and_a_folder() {
    let tmp = TempDir::new("vcs-content-missing-folder");
    let repo = init_repo(&tmp.join("repo"));
    fs::remove_file(repo.join("README.md")).unwrap();
    assert_eq!(ids(&repo, &["README.md"]), Ok(vec![PathContent::Missing]));
    assert_eq!(ids(&repo, &["src/deep"]), Ok(vec![PathContent::Folder]));
}

#[test]
fn content_ids_answers_mixed_paths_in_the_order_asked() {
    let tmp = TempDir::new("vcs-content-mixed");
    let repo = init_repo(&tmp.join("repo"));
    fs::write(repo.join("a.txt"), "a\n").unwrap();
    fs::write(repo.join("b.txt"), "b\n").unwrap();
    let (a, b) = (oracle_id(&tmp.path, b"a\n"), oracle_id(&tmp.path, b"b\n"));
    assert_ne!(a, b);
    let found = ids(&repo, &["b.txt", "gone.txt", "a.txt", "src"]);
    assert_eq!(
        found,
        Ok(vec![b, PathContent::Missing, a, PathContent::Folder])
    );
}

#[test]
fn content_ids_from_a_subfolder_takes_root_relative_paths() {
    let tmp = TempDir::new("vcs-content-subfolder");
    let repo = init_repo(&tmp.join("repo"));
    let asked = ["README.md", "src/deep/sub/leaf.ts", "src/deep"];
    let from_root = ids(&repo, &asked).unwrap();
    assert_eq!(
        from_root[1],
        oracle_id(&tmp.path, b"export const leaf = 1;\n")
    );
    assert_eq!(ids(&repo.join("src/deep"), &asked), Ok(from_root));
}

#[cfg(unix)]
#[test]
fn content_ids_hashes_names_that_need_quoting_as_those_files() {
    let tmp = TempDir::new("vcs-content-quoted");
    let repo = init_repo(&tmp.join("repo"));
    let names = [
        "\"quoted",
        "line\nfeed",
        "carriage\rreturn",
        "back\\slash",
        "trailing\r",
    ];
    let mut expected = Vec::new();
    for (at, name) in names.iter().enumerate() {
        let content = format!("content {at}\n");
        fs::write(repo.join(name), &content).unwrap();
        expected.push(oracle_id(&tmp.path, content.as_bytes()));
    }
    assert_eq!(ids(&repo, &names), Ok(expected));
}

#[cfg(unix)]
#[test]
fn content_ids_of_an_unreadable_file_is_failed() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = TempDir::new("vcs-content-unreadable");
    let repo = init_repo(&tmp.join("repo"));
    let file = repo.join("secret.txt");
    fs::write(&file, "secret\n").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&file).is_ok() {
        // Still readable (running as root): there is no unreadable file to ask about.
        return;
    }
    let found = ids(&repo, &["README.md", "secret.txt"]);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(found, Err(VcsError::Failed(_))), "{found:?}");
}

#[test]
fn content_ids_in_a_repository_whose_folder_name_ends_in_a_space_hashes_the_file() {
    let tmp = TempDir::new("vcs-content-space-top");
    let repo = init_repo(&tmp.join("repo "));
    fs::write(repo.join("README.md"), "# changed\n").unwrap();
    let expected = PathContent::Id(git_out(&repo, &["hash-object", "README.md"]));
    assert_eq!(ids(&repo, &["README.md"]), Ok(vec![expected]));
}

#[test]
fn content_ids_of_no_paths_is_empty_and_outside_git_is_not_a_working_copy() {
    let tmp = TempDir::new("vcs-content-empty");
    let repo = init_repo(&tmp.join("repo"));
    assert_eq!(ids(&repo, &[]), Ok(vec![]));
    let outside = tmp.join("plain");
    fs::create_dir(&outside).unwrap();
    assert_eq!(ids(&outside, &["file.txt"]), Err(VcsError::NotAWorkingCopy));
}
