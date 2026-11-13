use super::test_support::*;


#[test]
fn generic_file_span_and_optional_fields_match_the_native_walker_contract() {
    let result = run("\n\n", &Config::default());
    let file = &result.nodes[0];
    assert_eq!(
        (&*file.id, &*file.name, &*file.qualified_name),
        ("file:src/test.rs", "test.rs", "src/test.rs")
    );
    assert_eq!(
        (
            file.start_line,
            file.end_line,
            file.start_column,
            file.end_column
        ),
        (1, 3, 0, 0)
    );
    assert_eq!(file.is_exported, Some(false));
    assert!(file.signature.is_none() && file.is_async.is_none() && file.visibility.is_none());
    assert!(result.edges.is_empty() && result.errors.is_empty());
}

#[path = "members_types/native_fixture.rs"]
mod native_fixture;
#[path = "members_types/observe.rs"]
mod observe;
#[path = "core_state/recovery_u2_lifecycle.rs"]
mod recovery_u2_lifecycle;
#[path = "core_state/recovery_u2_controls_lists.rs"]
mod recovery_u2_controls_lists;
#[path = "core_state/recovery_u2_controls_hooks.rs"]
mod recovery_u2_controls_hooks;
#[path = "core_state/recovery_u2_controls_metadata.rs"]
mod recovery_u2_controls_metadata;
#[path = "core_state/recovery_u2_controls_options.rs"]
mod recovery_u2_controls_options;
#[path = "core_state/recovery_u2_context_members.rs"]
mod recovery_u2_context_members;
#[path = "core_state/recovery_u2_import_info.rs"]
mod recovery_u2_import_info;
#[path = "core_state/recovery_u2_joins.rs"]
mod recovery_u2_joins;
