use super::client_key::client_key;
use ::repo_state::git::temp_dir;

#[test]
fn a_path_that_does_not_exist_is_normalised() {
    assert_eq!(client_key("/x/./r/"), "/x/r");
}

#[cfg(unix)]
#[test]
fn an_existing_path_is_its_real_path() {
    let dir = temp_dir("client-key");
    std::fs::create_dir(dir.join("real")).unwrap();
    std::os::unix::fs::symlink(dir.join("real"), dir.join("link")).unwrap();
    assert_eq!(client_key(&dir.join("link").to_string_lossy()), dir.join("real").to_string_lossy());
}
