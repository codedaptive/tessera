//! Standard-library method names.

use super::is_std_method_name::is_std_method_name;
use crate::shared::Language;

#[test]
fn swifts_list_and_none_yet_for_the_others() {
    assert!(is_std_method_name(Language::Swift, "sorted"));
    assert!(is_std_method_name(Language::Swift, "map"));
    assert!(!is_std_method_name(Language::Swift, "imageCachedType"));
    assert!(!is_std_method_name(Language::Kotlin, "map"));
}
