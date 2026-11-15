use super::mention_search_options;

#[test]
fn mention_options_set_limit_and_platform_batch_with_other_defaults() {
    let options = mention_search_options(123);
    assert_eq!(options.max_hits, 123);
    assert_eq!(options.batch_bytes, if cfg!(windows) { 8 * 1024 } else { 200 * 1024 });
    assert_eq!(options.in_prefix, None);
    assert!(!options.fixed);
    assert!(!options.ignore_case);
    assert_eq!(options.rg_path, None);
    assert!(!options.strict);
    assert_eq!(options.focus, None);
}
