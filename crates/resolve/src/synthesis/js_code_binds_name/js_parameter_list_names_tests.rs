use super::js_parameter_list_names::js_parameter_list_names;

// Expectations read off the fork's pattern, 4fdda779 name-matcher.ts:13792-13796 with localBindingPatterns' `param`
// (:14062-14067) and PARAM_PART (:14021-14036).

#[test]
fn earlier_parameter_with_generic_type_holding_a_comma() {
    assert!(js_parameter_list_names("function f(a: Map<K, V>, Card) {", "Card"));
}

#[test]
fn earlier_parameter_with_arrow_default() {
    assert!(js_parameter_list_names("const g = (cmp = (a, b) => a - b, Card) => 1", "Card"));
}

#[test]
fn parameter_property_modifiers() {
    assert!(js_parameter_list_names("constructor(private readonly Card: Store) {", "Card"));
}

#[test]
fn return_type_holding_an_object_type() {
    assert!(js_parameter_list_names("delta(Card): { removed: T[] } {", "Card"));
}

#[test]
fn call_arguments_are_no_parameter_list() {
    assert!(!js_parameter_list_names("render(a, Card);", "Card"));
}

#[test]
fn string_argument_before_the_name_is_no_parameter() {
    assert!(!js_parameter_list_names("f('x', Card) {", "Card"));
}

#[test]
fn control_flow_head_is_no_parameter_list() {
    assert!(!js_parameter_list_names("while (Card) {", "Card"));
    assert!(!js_parameter_list_names("for  (Card) {", "Card"));
}

#[test]
fn keyword_suffix_of_a_longer_name_still_opens_a_list() {
    assert!(js_parameter_list_names("modif (Card) {", "Card"));
}

#[test]
fn name_prefix_of_a_longer_parameter_does_not_count() {
    assert!(!js_parameter_list_names("function f(Cards) {", "Card"));
}
