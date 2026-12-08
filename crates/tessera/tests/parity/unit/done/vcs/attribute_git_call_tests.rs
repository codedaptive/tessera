use crate::done::vcs::{attribute_git_call, Attribution};

#[test]
fn zut_attribute_git_call() {
    let ccvcslib = |name: &str| Attribution::Ccvcslib(name.to_string());
    let write = |name: &str| Attribution::Write(name.to_string());
    for (args, crates_vcs, want) in [
        (&["--literal-pathspecs", "ls-files", "--", "a.rs"][..], true, Attribution::CratesVcs),
        (&["config", "--bool", "core.sparseCheckout"][..], true, Attribution::CratesVcs),
        (&["--literal-pathspecs", "ls-files", "--", "a.rs"][..], false, ccvcslib("ls-files")),
        (&["config", "--bool", "core.sparseCheckout"][..], false, ccvcslib("config")),
        (&["config", "--get", "core.excludesFile"][..], true, ccvcslib("config")),
        (&["rev-parse", "--show-toplevel"][..], true, ccvcslib("rev-parse")),
        (&["-c", "core.quotePath=false", "diff", "--name-status"][..], true, ccvcslib("diff")),
        (&["ls-tree", "-r"][..], true, ccvcslib("ls-tree")),
        (&["ls-remote", "--tags", "origin"][..], true, ccvcslib("ls-remote")),
        (&["merge-base", "main", "HEAD"][..], true, ccvcslib("merge-base")),
        (&["cat-file", "--batch"][..], true, ccvcslib("cat-file")),
        (&["hash-object", "--stdin-paths"][..], true, ccvcslib("hash-object")),
        (&["--literal-pathspecs", "status"][..], true, ccvcslib("status")),
        (&["worktree", "list", "--porcelain"][..], true, ccvcslib("worktree")),
        (&["show", "HEAD:a.rs"][..], true, ccvcslib("show")),
        (&["check-ignore", "--stdin"][..], true, ccvcslib("check-ignore")),
        (&["rev-list", "--count", "HEAD"][..], true, ccvcslib("rev-list")),
        (&["-c", "user.name=x", "-c", "commit.gpgsign=false", "commit", "-q"][..], true, write("commit")),
        (&["-c", "core.autocrlf=false", "--literal-pathspecs", "add", "-f"][..], true, write("add")),
        (&["-c", "advice.detachedHead=false", "checkout", "--quiet"][..], true, write("checkout")),
        (&["clone", "--quiet"][..], true, write("clone")),
        (&["init", "-q"][..], true, write("init")),
        (&["update-index", "-z", "--index-info"][..], true, write("update-index")),
        (&["worktree", "add", "../wt"][..], true, write("worktree")),
        (&["worktree", "remove", "../wt"][..], true, write("worktree")),
        (&["worktree", "prune"][..], true, write("worktree")),
        (&["hash-object", "-w", "--stdin"][..], true, write("hash-object")),
        (&["hash-object", "--stdin", "-w"][..], true, write("hash-object")),
        (&["fetch", "origin"][..], true, Attribution::Unattributed),
        (&["-c", "x=y"][..], true, Attribution::Unattributed),
        (&["--version"][..], true, Attribution::Unattributed),
        (&[][..], true, Attribution::Unattributed),
    ] {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        assert_eq!(attribute_git_call(&args, crates_vcs), want, "{args:?} crates_vcs={crates_vcs}");
    }
}
