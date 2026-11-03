use super::*;
#[test]
fn disabled_without_explicit_opt_in() {
    for x in [None, Some(""), Some("0"), Some("false")] {
        assert!(!explore_dedup_enabled(x));
    }
    for x in ["1", " TRUE ", "on", "yes"] {
        assert!(explore_dedup_enabled(Some(x)));
    }
}
