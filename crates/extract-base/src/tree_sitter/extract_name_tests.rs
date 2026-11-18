use super::{test_support::*, LanguageHooks};
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct Rename;
impl LanguageHooks for Rename {
    fn resolve_name(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("renamed".into())
    }
    fn recover_mangled_name(&self, name: String) -> String {
        format!("{name}_fixed")
    }
}
#[test]
fn a_resolved_name_still_gets_the_common_name_recovery() {
    let result = run(
        "fn original() {}",
        &Config {
            hooks: Box::new(Rename),
            ..Default::default()
        },
    );
    assert_eq!(result.nodes[1].name, "renamed_fixed");
}

#[path = "members_types/native_fixture.rs"]
mod native_fixture;
#[path = "members_types/observe.rs"]
mod observe;
#[path = "declarations/recovery_u2_names.rs"]
mod recovery_u2_names;
