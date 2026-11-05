use super::newer_release_tags;

fn tag(name: &str) -> String {
    format!("0123456789abcdef0123456789abcdef01234567\trefs/tags/{name}")
}

fn ls_remote(tags: &[&str]) -> String {
    tags.iter().map(|t| tag(t)).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_release_that_is_not_a_v_tag_is_an_error() {
    for release in ["unknown", "1.2.0", "v1.2", "v1.2.0+", "v01.2.0", ""] {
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
fn built_release_metadata_is_ignored_for_precedence() {
    let remote = ls_remote(&["v1.1.0", "v1.1.0+build.2", "v1.2.0"]);
    assert_eq!(newer_release_tags("v1.1.0+build.1", &remote), Ok(vec!["v1.2.0".to_string()]));
}

#[test]
fn remote_build_metadata_is_kept_and_peeled_duplicates_collapse() {
    let remote = ls_remote(&["v1.2.0+build.1", "v1.2.0+build.1^{}"]);
    assert_eq!(newer_release_tags("v1.1.0", &remote), Ok(vec!["v1.2.0+build.1".to_string()]));
}

#[test]
fn equal_precedence_tags_with_distinct_metadata_are_kept_in_byte_order() {
    // SemVer ignores build metadata for precedence, so neither published tag supersedes the other.
    let remote = ls_remote(&["v1.1.0+b", "v1.1.0", "v1.1.0+a"]);
    assert_eq!(
        newer_release_tags("v1.0.0", &remote),
        Ok(vec!["v1.1.0".to_string(), "v1.1.0+a".to_string(), "v1.1.0+b".to_string()])
    );
}

#[test]
fn prerelease_tags_are_sorted_by_semver_precedence() {
    let remote = ls_remote(&["v1.0.0", "v1.0.0-rc.1", "v1.0.0-beta", "v1.0.0-alpha.1", "v1.0.0-alpha", "v0.9.0"]);
    assert_eq!(
        newer_release_tags("v1.0.0-alpha", &remote),
        Ok(vec!["v1.0.0-alpha.1".to_string(), "v1.0.0-beta".to_string(), "v1.0.0-rc.1".to_string(), "v1.0.0".to_string()])
    );
}

#[test]
fn prerelease_of_a_newer_version_is_newer_than_a_stable_release() {
    assert_eq!(
        newer_release_tags("v1.1.0", &ls_remote(&["v1.2.0-rc.1"])),
        Ok(vec!["v1.2.0-rc.1".to_string()])
    );
}

#[test]
fn prerelease_of_the_same_version_is_older_than_a_stable_release() {
    assert_eq!(newer_release_tags("v1.1.0", &ls_remote(&["v1.1.0-rc.1"])), Ok(vec![]));
}

#[test]
fn non_semver_tags_are_ignored() {
    let remote = ls_remote(&["2.0.0", "release-2", "v2", "v2.0", "v01.2.0", "V2.0.0", "v1.1.0"]);
    assert_eq!(newer_release_tags("v1.0.0", &remote), Ok(vec!["v1.1.0".to_string()]));
}
