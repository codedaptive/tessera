use super::marker_block::marker_block;

#[test]
fn names_its_root_and_quotes_it_for_sh() {
    let block = marker_block("/r/it's here");
    let lines: Vec<&str> = block.lines().collect();
    assert_eq!(lines.first(), Some(&"# >>> codegraph sync hook >>>"));
    assert_eq!(lines.last(), Some(&"# <<< codegraph sync hook <<<"));
    assert!(lines.contains(&"# codegraph-root: /r/it's here"));
    assert!(lines.contains(&"  ( codegraph sync '/r/it'\\''s here' >/dev/null 2>&1 & ) >/dev/null 2>&1"));
    assert_eq!(lines.len(), 9);
}
