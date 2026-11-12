use std::fs;

use crate::discover::read_git_exclude_extra_patterns;

mod integration {
    use super::*;

    #[test]
    fn reads_info_exclude_and_the_configured_excludes_file() {
        let root = std::env::temp_dir().join(format!("tessera-extra-excludes-{}", std::process::id()));
        fs::create_dir_all(root.join("repo")).unwrap();
        let repo = root.join("repo");
        shared::test_repo::git(&repo, &["init", "-q"]);
        fs::write(repo.join(".git/info/exclude"), "worktrees/\n").unwrap();
        fs::write(root.join("global-excludes"), "scratch/\n").unwrap();
        let excludes = root.join("global-excludes");
        shared::test_repo::git(&repo, &["config", "core.excludesFile", &excludes.to_string_lossy()]);
        let lines = read_git_exclude_extra_patterns(&repo);
        assert_eq!(lines.iter().filter(|line| *line == "worktrees/").count(), 1, "{lines:?}");
        assert!(lines.contains(&"scratch/".to_string()), "{lines:?}");
        fs::remove_dir_all(&root).unwrap();
    }
}
