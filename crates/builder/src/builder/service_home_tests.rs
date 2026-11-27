use std::path::PathBuf;

use super::service_home::service_home;

// A set `HOME` is the home; an empty one counts as unset, so both fall back to the account's home, never "".
#[test]
fn service_home_is_a_set_home_else_the_account_home() {
    let set = service_home(&|name: &str| (name == "HOME").then(|| "/Users/someone".to_string()));
    assert_eq!(set, Some(PathBuf::from("/Users/someone")));
    let empty = service_home(&|name: &str| (name == "HOME").then(String::new));
    let unset = service_home(&|_: &str| None);
    assert_eq!(empty, unset, "an empty HOME falls back as an unset one does");
    assert_ne!(empty, Some(PathBuf::new()), "an empty HOME is never the home");
}
