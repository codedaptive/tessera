use super::script_blocks;

#[test]
fn finds_each_block_with_its_attributes_and_content_line() {
    let src = b"<template>\n</template>\n<script setup\n  lang=\"ts\">\nconst a = 1\n</script>\n<script>x</script>\n";
    let blocks = script_blocks(src);
    assert_eq!(blocks.len(), 2);
    assert_eq!(&src[blocks[0].attrs.clone()], b" setup\n  lang=\"ts\"");
    assert_eq!(&src[blocks[0].content.clone()], b"\nconst a = 1\n");
    assert_eq!(blocks[0].start_line, 3, "the line of the opening tag's `>`");
    assert_eq!(&src[blocks[1].attrs.clone()], b"");
    assert_eq!(&src[blocks[1].content.clone()], b"x");
    assert_eq!(blocks[1].start_line, 6);
}

#[test]
fn needs_an_exact_closing_tag_and_a_space_before_attributes() {
    assert!(script_blocks(b"<script>a</script >").is_empty());
    assert!(script_blocks(b"<scripts>a</script>").is_empty());
    assert_eq!(script_blocks(b"<script></script>").len(), 1);
}
