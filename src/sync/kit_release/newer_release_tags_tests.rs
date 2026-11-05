use super::newer_release_tags;

fn tag(name: &str) -> String {
    format!("0123456789abcdef0123456789abcdef01234567\trefs/tags/{name}")
}

fn ls_remote(tags: &[&str]) -> String {
    tags.iter().map(|t| tag(t)).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_release_that_is_not_a_v_tag_is_an_error() {
    for release in ["unknown", "1.2.0", "v1.2", "v1.2.0-rc.1", ""] {
        let error = newer_release_tags(release, &ls_remote(&["v9.0.0"])).expect_err(release);
        assert!(error.contains(release), "{error:?} names {release:?}");
    }
}

#[test]
fn no_tags_means_none_newer() {
    assert_eq!(newer_release_tags("v1.0.0", ""), Ok(vec![]));
}

#[test]
fn only_strictly_newer_tags_by_numeric_compare_are_kept() {
    let remote = ls_remote(&["v1.8.3", "v1.9.0", "v1.10.0", "v2.0.0", "v1.9.1"]);
    assert_eq!(
        newer_release_tags("v1.9.0", &remote),
        Ok(vec!["v1.9.1".to_string(), "v1.10.0".to_string(), "v2.0.0".to_string()])
    );
}

#[test]
fn equal_and_older_tags_are_none_newer() {
    assert_eq!(newer_release_tags("v1.9.0", &ls_remote(&["v1.9.0", "v1.8.9", "v0.20.0"])), Ok(vec![]));
}

#[test]
fn peeled_lines_collapse_and_tags_are_deduped_and_sorted_ascending() {
    let remote = ls_remote(&["v1.3.0", "v1.3.0^{}", "v1.2.0", "v1.2.0^{}", "v1.3.0"]);
    assert_eq!(newer_release_tags("v1.1.0", &remote), Ok(vec!["v1.2.0".to_string(), "v1.3.0".to_string()]));
}

#[test]
fn non_v_pre_release_and_build_tags_are_ignored() {
    let remote = ls_remote(&["2.0.0", "release-2", "v2.0.0-rc.1", "v2.0.0+build.5", "v2", "v2.0", "v1.1.0"]);
    assert_eq!(newer_release_tags("v1.0.0", &remote), Ok(vec!["v1.1.0".to_string()]));
}
