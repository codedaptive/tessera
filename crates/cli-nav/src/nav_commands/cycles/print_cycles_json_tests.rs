//! JSON formatting of empty and populated cycle reports.

use super::print_cycles_json;

fn render(cycles: &[Vec<String>]) -> String {
    let mut out = Vec::new();
    print_cycles_json(cycles, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn zut_empty_json_contains_zero_count_and_empty_array() {
    assert_eq!(render(&[]), "{\n  \"count\": 0,\n  \"cycles\": []\n}\n");
}

#[test]
fn zut_one_group_json_is_pretty_printed_with_count_first() {
    let cycles = vec![vec!["src/a.ts".into(), "src/b.ts".into()]];
    assert_eq!(render(&cycles), "{\n  \"count\": 1,\n  \"cycles\": [\n    [\n      \"src/a.ts\",\n      \"src/b.ts\"\n    ]\n  ]\n}\n");
}
