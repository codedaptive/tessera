use super::block_roots::block_roots;

#[test]
fn lists_each_complete_block_with_the_root_it_names() {
    let text = "#!/bin/sh\n# >>> codegraph sync hook >>>\n# codegraph-root: /a\n# <<< codegraph sync hook <<<\n\
                echo x\n  # >>> codegraph sync hook >>>\n  # <<< codegraph sync hook <<<\n\
                # >>> codegraph sync hook >>>\n# codegraph-root: /unterminated\n";
    assert_eq!(block_roots(text), vec![Some("/a".to_string()), None]);
    assert!(block_roots("#!/bin/sh\necho x\n").is_empty());
}
