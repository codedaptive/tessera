//! Home lookup is read-only and uses the configured home when nonempty.

use std::path::PathBuf;

use super::real_home::real_home;

#[test]
fn nonempty_home_environment_takes_precedence() {
    if let Some(home) = std::env::var_os("HOME").filter(|home| !home.is_empty()) {
        assert_eq!(real_home(), Some(PathBuf::from(home)));
    }
}
