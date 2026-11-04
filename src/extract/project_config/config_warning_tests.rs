//! `config_warning` formats the fork's default `logWarn` output with its single context argument.
//! A supported message placeholder consumes the context; otherwise it is appended using Node-style inspect.

use std::path::Path;

use super::config_warning::config_warning;

#[test]
fn malformed_json_has_the_message_then_the_file_and_error_context_as_node_inspects_it() {
    let warning = config_warning(
        Path::new("/project/codegraph.json"), "Ignoring codegraph.json: not valid JSON", Some("bad")
    );
    assert_eq!(
        warning,
        "[CodeGraph] Ignoring codegraph.json: not valid JSON { file: '/project/codegraph.json', error: 'bad' }"
    );
}

#[test]
fn validation_diagnostics_keep_the_message_verbatim_and_only_add_file_context() {
    let message = "Ignoring a \"deprioritize\" entry in codegraph.json: every pattern must be a non-empty string";
    assert_eq!(config_warning(Path::new("root/codegraph.json"), message, None), format!(
        "[CodeGraph] {message} {{ file: 'root/codegraph.json' }}"
    ));
}

#[test]
fn a_path_with_an_apostrophe_is_inspected_in_double_quotes() {
    assert_eq!(
        config_warning(Path::new("root/it's/codegraph.json"), "Message", None),
        "[CodeGraph] Message { file: \"root/it's/codegraph.json\" }"
    );
}

#[test]
fn a_path_with_a_double_quote_is_inspected_in_single_quotes() {
    assert_eq!(
        config_warning(Path::new("root/\"x\"/codegraph.json"), "Message", None),
        "[CodeGraph] Message { file: 'root/\"x\"/codegraph.json' }"
    );
}

#[test]
fn a_backslash_in_the_path_is_inspected_as_a_doubled_backslash() {
    assert_eq!(
        config_warning(Path::new("root\\x/codegraph.json"), "Message", None),
        "[CodeGraph] Message { file: 'root\\\\x/codegraph.json' }"
    );
}

#[test]
fn a_newline_in_the_path_is_inspected_as_backslash_n() {
    assert_eq!(
        config_warning(Path::new("root/a\nb/codegraph.json"), "Message", None),
        "[CodeGraph] Message { file: 'root/a\\nb/codegraph.json' }"
    );
}

#[test]
fn an_apostrophe_in_the_error_context_is_inspected_in_double_quotes() {
    assert_eq!(
        config_warning(Path::new("/project/codegraph.json"), "Message", Some("it's bad")),
        "[CodeGraph] Message { file: '/project/codegraph.json', error: \"it's bad\" }"
    );
}

#[test]
fn the_single_context_argument_is_consumed_by_the_first_supported_format_specifier() {
    for specifier in ["%s", "%o", "%O"] {
        assert_eq!(config_warning(Path::new("p"), &format!("{specifier} %s %% %d"), None),
            "[CodeGraph] { file: 'p' } %s % %d");
    }
    for specifier in ["%d", "%i", "%f"] {
        assert_eq!(config_warning(Path::new("p"), specifier, None), "[CodeGraph] NaN");
    }
    assert_eq!(config_warning(Path::new("p"), "%c %o", None), "[CodeGraph]  %o");
    assert_eq!(config_warning(Path::new("p"), "%j", Some("a\nb")),
        "[CodeGraph] {\"file\":\"p\",\"error\":\"a\\nb\"}");
}

#[test]
fn literal_percent_and_unknown_formats_do_not_consume_the_context() {
    assert_eq!(config_warning(Path::new("p"), "%% %q %", None),
        "[CodeGraph] % %q % { file: 'p' }");
}

#[test]
fn long_contexts_wrap_independently_of_message_length() {
    assert_eq!(config_warning(Path::new(&"p".repeat(60)), "Message", Some("bad")),
        format!("[CodeGraph] Message {{\n  file: '{}',\n  error: 'bad'\n}}", "p".repeat(60)));
    assert_eq!(config_warning(Path::new("p"), &"m".repeat(100), None),
        format!("[CodeGraph] {} {{ file: 'p' }}", "m".repeat(100)));
}
