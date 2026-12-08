use crate::done::vcs::{attribute_git_call, Attribution};

#[test]
fn zut_attribute_git_call() {
    let ccvcslib = |name: &str| Attribution::Ccvcslib(name.to_string());
    for (args, want) in [
        (&["--literal-pathspecs", "ls-files", "--", "a.rs"][..], Attribution::CratesVcs),
        (&["config", "--bool", "core.sparseCheckout"][..], Attribution::CratesVcs),
        (&["config", "--get", "core.excludesFile"][..], ccvcslib("config")),
        (&["rev-parse", "--show-toplevel"][..], ccvcslib("rev-parse")),
        (&["-c", "core.quotePath=false", "diff", "--name-status"][..], ccvcslib("diff")),
        (&["-c", "user.name=x", "-c", "commit.gpgsign=false", "commit", "-q"][..], ccvcslib("commit")),
        (&["-c", "core.autocrlf=false", "--literal-pathspecs", "add", "-f"][..], ccvcslib("add")),
        (&["-c", "advice.detachedHead=false", "checkout", "--quiet"][..], ccvcslib("checkout")),
        (&["ls-tree", "-r"][..], ccvcslib("ls-tree")),
        (&["ls-remote", "--tags", "origin"][..], ccvcslib("ls-remote")),
        (&["merge-base", "main", "HEAD"][..], ccvcslib("merge-base")),
        (&["clone", "--quiet"][..], ccvcslib("clone")),
        (&["cat-file", "--batch"][..], ccvcslib("cat-file")),
        (&["hash-object", "--stdin-paths"][..], ccvcslib("hash-object")),
        (&["update-index", "-z", "--index-info"][..], ccvcslib("update-index")),
        (&["--literal-pathspecs", "status"][..], ccvcslib("status")),
        (&["fetch", "origin"][..], Attribution::Unattributed),
        (&["-c", "x=y"][..], Attribution::Unattributed),
        (&["--version"][..], Attribution::Unattributed),
        (&[][..], Attribution::Unattributed),
    ] {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        assert_eq!(attribute_git_call(&args), want, "{args:?}");
    }
}
