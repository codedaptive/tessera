//! `install_sync_hook_in` over real temp folders. These are RITs because it canonicalizes the root through
//! `shared::git::canonical_path` before anything else.

use std::path::Path;
use std::path::PathBuf;

use ::index::install_sync_hook_in;
use ::index::DEFAULT_SYNC_HOOKS;
use ::index::GitHookName;
use ::repo_state::git::temp_dir;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::shared::UNATTENDED_PROGRAM_NAME;

/// A fake whose working-copy root is `toplevel`.
fn repo_vcs(toplevel: PathBuf) -> ::repo_state::git::fake_vcs::FakeVcs {
    ::repo_state::git::fake_vcs::FakeVcs {
        working_copy_root: Box::new(move |cwd| {
            if cwd.starts_with(&toplevel) {
                Ok(toplevel.clone())
            } else {
                Err(::repo_state::VcsError::NotAWorkingCopy)
            }
        }),
        ..::repo_state::git::fake_vcs::FakeVcs::default()
    }
}

/// The hook file's text.
fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn rit_skips_when_no_hooks_directory_is_available() {
    let root = temp_dir("install-skip");
    let vcs = FakeVcs::default();
    let result = install_sync_hook_in(&vcs, &root, None, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.skipped.as_deref(), Some("not a git repository"));
    assert_eq!(result.hooks_dir, None);
}

#[test]
fn rit_line_break_is_rejected_before_a_missing_hooks_directory() {
    let root = temp_dir("install-line-break");
    let vcs = FakeVcs::default();
    let result = install_sync_hook_in(&vcs, &root.join("a\nb"), None, &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.skipped.as_deref(), Some("the project path contains a line break"));
    assert!(vcs.calls.borrow().is_empty());
}

#[test]
fn rit_installs_all_default_hooks_executable_invoking_the_program_sync() {
    let root = temp_dir("install-defaults");
    let vcs = repo_vcs(root.to_path_buf());
    let hooks = root.join(".git/hooks");
    let result = install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &DEFAULT_SYNC_HOOKS);
    assert_eq!(result.installed, DEFAULT_SYNC_HOOKS.to_vec());
    assert_eq!(result.hooks_dir, Some(hooks.clone()));
    assert_eq!(result.skipped, None);
    for hook in DEFAULT_SYNC_HOOKS {
        let file = hooks.join(hook.as_str());
        let text = read(&file);
        assert!(text.starts_with("#!/bin/sh\n# >>> codegraph sync hook >>>\n"), "{text}");
        assert!(
            text.contains(&format!("( {UNATTENDED_PROGRAM_NAME} sync '{}' >/dev/null 2>&1 & )", root.display()))
        );
        assert!(text.contains(&format!("command -v {UNATTENDED_PROGRAM_NAME}")));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o755);
        }
    }
}

#[test]
fn rit_reinstalling_does_not_duplicate_the_block() {
    let root = temp_dir("install-idempotent");
    let vcs = repo_vcs(root.to_path_buf());
    let hooks = root.join(".git/hooks");
    install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
    let first = read(&hooks.join("post-commit"));
    install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit]);
    let second = read(&hooks.join("post-commit"));
    assert_eq!(first, second);
    assert_eq!(second.matches("# >>> codegraph sync hook >>>").count(), 1);
}

#[test]
fn rit_keeps_a_user_hook_and_goes_right_after_its_shebang() {
    let root = temp_dir("install-user");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-merge"), "#!/bin/bash\n\necho user-hook\nexit 0\n").unwrap();
    let vcs = repo_vcs(root.to_path_buf());
    install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostMerge]);
    let text = read(&hooks.join("post-merge"));
    assert!(text.starts_with("#!/bin/bash\n# >>> codegraph sync hook >>>\n"), "{text}");
    assert!(text.ends_with("# <<< codegraph sync hook <<<\n\necho user-hook\nexit 0\n"), "{text}");
}

#[test]
fn rit_leaves_a_hook_in_another_language_untouched() {
    let root = temp_dir("install-python");
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    std::fs::write(hooks.join("post-commit"), "#!/usr/bin/env python3\nprint('hi')\n").unwrap();
    let vcs = repo_vcs(root.to_path_buf());
    let result =
        install_sync_hook_in(&vcs, &root, Some(hooks.clone()), &[GitHookName::PostCommit, GitHookName::PostMerge]);
    assert_eq!(result.unsupported, vec![GitHookName::PostCommit]);
    assert_eq!(result.installed, vec![GitHookName::PostMerge]);
    assert_eq!(read(&hooks.join("post-commit")), "#!/usr/bin/env python3\nprint('hi')\n");
}

#[test]
fn rit_honours_the_explicit_hooks_path() {
    let root = temp_dir("install-hooks-path");
    let custom = root.join("custom-hooks");
    let vcs = repo_vcs(root.to_path_buf());
    let result = install_sync_hook_in(&vcs, &root, Some(custom.clone()), &[GitHookName::PostCheckout]);
    assert_eq!(result.hooks_dir, Some(custom.clone()));
    assert!(custom.join("post-checkout").exists());
}
