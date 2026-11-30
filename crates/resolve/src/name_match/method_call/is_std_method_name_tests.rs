//! Standard-library method names.

use super::is_std_method_name::is_std_method_name;
use crate::name_match::is_std_method_name as public_is_std_method_name;
use ::shared::Language;

#[test]
fn zut_is_std_method_name_public_path_dispatches_by_language() {
    assert!(public_is_std_method_name(Language::Rust, "unwrap"));
    assert!(public_is_std_method_name(Language::Swift, "sorted"));
    assert!(!public_is_std_method_name(Language::Kotlin, "sorted"));
}

#[test]
fn zut_swifts_list_and_none_yet_for_the_others() {
    assert!(is_std_method_name(Language::Swift, "sorted"));
    assert!(is_std_method_name(Language::Swift, "map"));
    assert!(!is_std_method_name(Language::Swift, "imageCachedType"));
    assert!(!is_std_method_name(Language::Kotlin, "map"));
}

#[test]
fn zut_u3_rust_names_the_shared_broad_list_and_leaves_out_the_owner_specific_ones() {
    // fork name-matcher.ts:6875-6889 RUST_STD_METHODS: the Option/Result/iterator/collection names a project type
    // rarely carries itself. `get` and `set` are left out (serde's `Attr::set`, clap's own `get`).
    assert!(is_std_method_name(Language::Rust, "unwrap"));
    assert!(is_std_method_name(Language::Rust, "map"));
    assert!(is_std_method_name(Language::Rust, "len"));
    assert!(!is_std_method_name(Language::Rust, "get"));
    assert!(!is_std_method_name(Language::Rust, "set"));
    assert!(!is_std_method_name(Language::Rust, "short"));
}

#[test]
fn zut_python_answers_from_its_list_and_the_js_family_has_none() {
    // name-matcher.ts:6732-6739 PYTHON_STD_METHODS; :6818-6833 gives JavaScript and TypeScript no list.
    assert!(is_std_method_name(Language::Python, "setdefault"));
    assert!(is_std_method_name(Language::Python, "append"));
    assert!(!is_std_method_name(Language::Python, "unwrap"));
    assert!(!is_std_method_name(Language::Python, "to_wire"));
    assert!(!is_std_method_name(Language::Javascript, "get"));
    assert!(!is_std_method_name(Language::Typescript, "map"));
}

#[test]
fn zut_dart_answers_from_its_list() {
    // name-matcher.ts:6860-6868 DART_STD_METHODS holds `endsWith` and `firstWhere`, not Python's `endswith`.
    assert!(is_std_method_name(Language::Dart, "endsWith"));
    assert!(is_std_method_name(Language::Dart, "firstWhere"));
    assert!(!is_std_method_name(Language::Dart, "endswith"));
}
