//! Which words the cwd route takes: route selection alone, no command runs.

use super::cwd_route::cwd_route;

#[test]
fn zut_words_that_are_not_cwd_commands_have_no_route() {
    for word in ["index", "serve", "bogus", "-x", "--help"] {
        assert!(cwd_route(word, &[]).is_none(), "{word}");
    }
}

#[test]
fn zut_xiu_words_route_to_their_commands_with_their_arguments() {
    let args = vec!["src/a.ts".to_string(), "--json".to_string()];
    let rows: [(&str, usize); 3] = [
        ("symbol", ::cli_host::tool_forms::symbol_command as usize),
        ("symbols-in", ::cli_host::tool_forms::symbols_in_command as usize),
        ("changed", ::cli_host::tool_forms::changed_command as usize),
    ];
    for (word, want) in rows {
        let (command, routed) = cwd_route(word, &args).expect(word);
        assert_eq!((command as usize, routed), (want, args.clone()), "{word}");
    }
}
