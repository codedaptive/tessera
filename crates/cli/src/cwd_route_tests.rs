//! Which words the cwd route takes: route selection alone, no command runs.

use super::cwd_route::cwd_route;

#[test]
fn zut_words_that_are_not_cwd_commands_have_no_route() {
    for word in ["index", "serve", "bogus", "-x", "--help"] {
        assert!(cwd_route(word, &[]).is_none(), "{word}");
    }
}
