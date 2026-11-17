use super::{orphans_cli_args::OrphansCliArgs, orphans_handler_args::orphans_handler_args};
use serde_json::json;

#[test]
fn zut_absent_base_and_path_produce_only_text_format() {
    let args = OrphansCliArgs { base: None, json: false, path: Some("repo".into()) };
    assert_eq!(orphans_handler_args(&args), json!({"format": "text"}).as_object().unwrap().clone());
}

#[test]
fn zut_given_base_is_a_json_string() {
    let args = OrphansCliArgs { base: Some("C1".into()), json: false, path: None };
    assert_eq!(orphans_handler_args(&args), json!({"base": "C1", "format": "text"}).as_object().unwrap().clone());
}

#[test]
fn zut_empty_base_is_still_given() {
    let args = OrphansCliArgs { base: Some(String::new()), json: false, path: None };
    assert_eq!(orphans_handler_args(&args), json!({"base": "", "format": "text"}).as_object().unwrap().clone());
}

#[test]
fn zut_json_selects_json_format() {
    let args = OrphansCliArgs { base: Some("C1".into()), json: true, path: Some("repo".into()) };
    assert_eq!(orphans_handler_args(&args), json!({"base": "C1", "format": "json"}).as_object().unwrap().clone());
}
