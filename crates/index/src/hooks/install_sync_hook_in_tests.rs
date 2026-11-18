//! Tests of `install_sync_hook_in`: the one case that replaces an older block of its own tree, which writes real hook
//! files and stays here because its expected block is built from the `hooks`-private `marker_block` and `root_key`. The
//! other install cases are RITs in `crates/tessera/tests/sync/index_install_sync_hook_in.rs`.

mod integration {
    use ::repo_state::git::temp_dir;

    use super::super::hooks_test_support::{read, repo_vcs};
    use super::super::{install_sync_hook_in, GitHookName};

    #[test]
    fn zit_install_replaces_an_older_block_of_its_own_tree() {
        let root = temp_dir("install-older-block");
        let vcs = repo_vcs(root.to_path_buf());
        let hooks = root.join(".git/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(
            hooks.join("post-commit"),
            "#!/bin/sh\n# >>> codegraph sync hook >>>\ncodegraph sync\n# <<< codegraph sync hook <<<\necho mine\n",
        ).unwrap();
        let result = install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
        assert_eq!(result.installed, vec![GitHookName::PostCommit]);
        assert_eq!(
            read(&hooks.join("post-commit")),
            format!(
                "#!/bin/sh\n{}\n\necho mine\n",
                super::super::marker_block::marker_block(&super::super::root_key::root_key(&root)),
            ),
        );
    }
}
