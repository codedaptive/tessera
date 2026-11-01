use super::covered_lines;

#[test]
fn covers_script_and_style_elements_line_to_line() {
    let src = b"<p/>\n<script lang=\"ts\">\nlet a\n</script>\n<style>\n.a{}</style><i/>\n<style>x</script>";
    assert_eq!(covered_lines(src), [(1, 3), (4, 5)], "an element runs to a closing tag of its own name");
}

#[test]
fn nothing_covered_without_elements() {
    assert!(covered_lines(b"<template><p/></template>").is_empty());
}
