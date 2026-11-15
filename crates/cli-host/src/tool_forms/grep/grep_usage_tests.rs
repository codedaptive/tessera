use super::grep_usage::grep_usage;

#[test]
fn zut_usage_is_the_two_contract_lines() {
    assert_eq!(grep_usage(), "usage: tessera grep <pattern> [--in <path>] [--fixed] [-i|--ignore-case] [--strict] [--json] [-p|--path <projectRoot>]\n  (put -- before a pattern that starts with \"-\"; --strict leaves name-matched calls out of the in-edge counts)\n");
}
