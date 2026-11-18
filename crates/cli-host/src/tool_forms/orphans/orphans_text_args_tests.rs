use super::{orphans_cli_args::OrphansCliArgs, orphans_text_args::orphans_text_args};
use tool_orphans::handlers::orphans::OrphansArgs;

#[test]
fn zut_absent_base_and_path_produce_text_format() {
    let args = OrphansCliArgs { base: None, json: false, path: Some("repo".into()) };
    assert_eq!(orphans_text_args(&args), OrphansArgs { base: None, format: Some("text".into()) });
}

#[test]
fn zut_given_base_is_preserved() {
    let args = OrphansCliArgs { base: Some("C1".into()), json: false, path: None };
    assert_eq!(orphans_text_args(&args), OrphansArgs { base: Some("C1".into()), format: Some("text".into()) });
}

#[test]
fn zut_empty_base_is_still_given() {
    let args = OrphansCliArgs { base: Some(String::new()), json: false, path: None };
    assert_eq!(orphans_text_args(&args), OrphansArgs { base: Some(String::new()), format: Some("text".into()) });
}

#[test]
fn zut_json_selects_json_format() {
    let args = OrphansCliArgs { base: Some("C1".into()), json: true, path: Some("repo".into()) };
    assert_eq!(orphans_text_args(&args), OrphansArgs { base: Some("C1".into()), format: Some("json".into()) });
}
