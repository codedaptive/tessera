use super::index_build_label::index_build_label;

#[test]
fn zut_version_without_prefix() {
    assert_eq!(
        index_build_label(Some("1.6.2"), Some(28)),
        "CodeGraph v1.6.2 (extraction 28)"
    );
}

#[test]
fn zut_version_with_prefix() {
    assert_eq!(
        index_build_label(Some("v1.6.2"), Some(28)),
        "CodeGraph v1.6.2 (extraction 28)"
    );
}

#[test]
fn zut_only_one_leading_v_is_removed() {
    assert_eq!(
        index_build_label(Some("vv1.6.2"), Some(28)),
        "CodeGraph vv1.6.2 (extraction 28)"
    );
}

#[test]
fn zut_unknown_extraction() {
    assert_eq!(
        index_build_label(Some("1.6.2"), None),
        "CodeGraph v1.6.2 (extraction unknown)"
    );
}

#[test]
fn zut_missing_version() {
    assert_eq!(
        index_build_label(None, Some(27)),
        "an earlier CodeGraph version (extraction 27)"
    );
}

#[test]
fn zut_empty_version_and_unknown_extraction() {
    assert_eq!(
        index_build_label(Some(""), None),
        "an earlier CodeGraph version (extraction unknown)"
    );
}
