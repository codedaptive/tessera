use super::prompt_hook_disabled::prompt_hook_disabled;

#[test]
fn zut_only_the_two_switch_values_disable_the_hook() {
    // (variables set, disabled)
    let cases: [(&[(&str, &str)], bool); 8] = [
        (&[], false),
        (&[("CODEGRAPH_NO_PROMPT_HOOK", "1")], true),
        (&[("CODEGRAPH_PROMPT_HOOK", "0")], true),
        (&[("CODEGRAPH_NO_PROMPT_HOOK", "0")], false),
        (&[("CODEGRAPH_NO_PROMPT_HOOK", "")], false),
        (&[("CODEGRAPH_PROMPT_HOOK", "1")], false),
        (&[("CODEGRAPH_PROMPT_HOOK", "")], false),
        (&[("CODEGRAPH_NO_PROMPT_HOOK", "0"), ("CODEGRAPH_PROMPT_HOOK", "0")], true),
    ];
    for (vars, disabled) in cases {
        let env = |name: &str| vars.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string());
        assert_eq!(prompt_hook_disabled(&env), disabled, "{vars:?}");
    }
}
