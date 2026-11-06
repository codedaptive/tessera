use super::write_hook::write_hook;
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn writes_the_file_and_fails_on_a_missing_folder() {
    let dir = temp_dir("write-hook");
    write_hook(&dir.join("post-commit"), "#!/bin/sh\n").unwrap();
    assert_eq!(std::fs::read_to_string(dir.join("post-commit")).unwrap(), "#!/bin/sh\n");
    assert!(write_hook(&dir.join("missing/post-commit"), "x").is_err());
}
