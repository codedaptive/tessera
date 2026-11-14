use super::{blast_cli_args::BlastCliArgs, parse_blast_argv::parse_blast_argv};

fn parse(args: &[&str]) -> BlastCliArgs {
    parse_blast_argv(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn reads_long_flags() {
    let args = parse(&["--base", "main", "--depth", "all", "--format", "json"]);
    assert_eq!(args.base.as_deref(), Some("main"));
    assert_eq!(args.depth.as_deref(), Some("all"));
    assert_eq!(args.format.as_deref(), Some("json"));
}

#[test]
fn reads_short_flags() {
    let args = parse(&["-b", "origin/main", "-d", "3", "-f", "markdown"]);
    assert_eq!(args.base.as_deref(), Some("origin/main"));
    assert_eq!(args.depth.as_deref(), Some("3"));
    assert_eq!(args.format.as_deref(), Some("markdown"));
}

#[test]
fn absent_flags_are_unset() {
    assert_eq!(parse(&[]), BlastCliArgs::default());
}

#[test]
fn reads_equals_forms() {
    let args = parse(&["--base=origin/main", "--depth=3", "--format=markdown"]);
    assert_eq!(args.base.as_deref(), Some("origin/main"));
    assert_eq!(args.depth.as_deref(), Some("3"));
    assert_eq!(args.format.as_deref(), Some("markdown"));
}

#[test]
fn equals_splits_only_once() {
    assert_eq!(parse(&["--base=a=b"]).base.as_deref(), Some("a=b"));
}

#[test]
fn last_flag_without_value_is_error() {
    assert_eq!(parse(&["--base"]).error.as_deref(), Some("✗ --base needs a value"));
    assert_eq!(parse(&["-d", "3", "--format"]).error.as_deref(), Some("✗ --format needs a value"));
}

#[test]
fn known_next_flag_is_not_consumed_as_value() {
    let args = parse(&["--base", "--depth", "3"]);
    assert_eq!(args.error.as_deref(), Some("✗ --base needs a value"));
    assert_eq!(args.base, None);
    assert_eq!(parse(&["-b", "--format=json"]).error.as_deref(), Some("✗ -b needs a value"));
    assert_eq!(parse(&["--base", "--strict"]).error.as_deref(), Some("✗ --base needs a value"));
}

#[test]
fn empty_equals_value_is_error() {
    assert_eq!(parse(&["--depth="]).error.as_deref(), Some("✗ --depth needs a value"));
}

#[test]
fn unknown_dash_token_is_a_value() {
    let args = parse(&["--depth", "-1"]);
    assert_eq!(args.error, None);
    assert_eq!(args.depth.as_deref(), Some("-1"));
}

#[test]
fn ignores_object_prototype_tokens() {
    let args = parse(&["toString", "constructor", "--base", "constructor"]);
    assert_eq!(args, BlastCliArgs { base: Some("constructor".into()), ..Default::default() });
}

#[test]
fn reads_path_in_long_short_and_equals_forms() {
    for args in [&["--path", "repo"][..], &["-p", "repo"], &["--path=repo"], &["-p=repo"]] {
        assert_eq!(parse(args).path.as_deref(), Some("repo"));
    }
}

#[test]
fn repeated_flags_keep_last_value() {
    assert_eq!(parse(&["--base", "one", "-b", "two"]).base.as_deref(), Some("two"));
}

#[test]
fn strict_switch_rejects_a_value() {
    assert!(parse(&["--strict"]).strict);
    assert_eq!(parse(&["--strict=yes"]).error.as_deref(), Some("✗ --strict takes no value"));
}

#[test]
fn missing_path_value_is_an_error() {
    assert_eq!(parse(&["--path"]).error.as_deref(), Some("✗ --path needs a value"));
    assert_eq!(parse(&["-p", "--strict"]).error.as_deref(), Some("✗ -p needs a value"));
}
