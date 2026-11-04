use super::test_support::*;
use crate::shared::EdgeKind;

#[test]
fn record_types_and_default_values_are_consumed_and_fields_keep_optional_flags_unset() {
    let result = run("-module(m). -record(r, {x = build() :: term()}).");
    let field = named(&result, "x");
    assert_eq!(field.qualified_name, "m::r::x");
    assert!(field.signature.is_none() && field.is_static.is_none() && field.is_exported.is_none());
    assert!(references(&result, EdgeKind::Calls).is_empty());
}
