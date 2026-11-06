use super::block_owner::BlockOwner;
use super::hooks_test_support::repo_git;
use super::strip_marker_blocks::strip_marker_blocks;
use ::repo_state::git::fake_git::temp_dir;

#[test]
fn removes_its_block_and_the_blank_line_after_keeping_the_rest() {
    let top = temp_dir("strip");
    let git = repo_git(top.to_path_buf(), ".git/hooks");
    let owner = BlockOwner::new(&git, &top);
    let text = format!(
        "#!/bin/sh\n# >>> codegraph sync hook >>>\n# codegraph-root: {}\n# <<< codegraph sync hook <<<\n\n\
         # >>> codegraph sync hook >>>\n# codegraph-root: /other\n# <<< codegraph sync hook <<<\necho user\n",
        top.display()
    );
    assert_eq!(
        strip_marker_blocks(&text, &owner),
        "#!/bin/sh\n# >>> codegraph sync hook >>>\n# codegraph-root: /other\n# <<< codegraph sync hook <<<\necho user\n"
    );
}

#[test]
fn an_unterminated_block_runs_to_the_end() {
    let top = temp_dir("strip-open");
    let git = repo_git(top.to_path_buf(), ".git/hooks");
    let owner = BlockOwner::new(&git, &top);
    let text = format!("#!/bin/sh\necho a\n# >>> codegraph sync hook >>>\n# codegraph-root: {}\necho b", top.display());
    assert_eq!(strip_marker_blocks(&text, &owner), "#!/bin/sh\necho a");
}
