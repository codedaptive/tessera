use super::grep_options::GrepOptions;

#[test]
fn defaults_leave_search_unfiltered_with_documented_limits() {
    let opts = GrepOptions::default();
    assert_eq!(opts.in_prefix, None);
    assert_eq!(opts.focus, None);
    assert_eq!(opts.rg_path, None);
    assert_eq!(opts.max_hits, 300);
    assert_eq!(opts.batch_bytes, 200 * 1024);
    assert!(!opts.fixed);
    assert!(!opts.ignore_case);
    assert!(!opts.strict);
}
