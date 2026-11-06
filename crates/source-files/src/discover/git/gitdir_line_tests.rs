use crate::extract::discover::gitdir_target;

#[test]
fn reads_the_gitdir_line() {
    assert_eq!(gitdir_target("gitdir: /r/.git/worktrees/a\n"), Some("/r/.git/worktrees/a"));
    assert_eq!(gitdir_target("x\ngitdir:../m  \n"), Some("../m"));
    assert_eq!(gitdir_target("gitdir:   \n"), None);
    assert_eq!(gitdir_target("nothing"), None);
}
