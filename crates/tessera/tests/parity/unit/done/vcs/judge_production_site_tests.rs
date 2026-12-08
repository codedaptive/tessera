use crate::done::vcs::{judge_production_site, ProductionVerdict, Site, SiteClass, SiteKind};

fn site(text: &str, kind: SiteKind) -> Site {
    Site { path: "crates/a/src/b.rs".into(), line: 4, text: text.into(), kind }
}

fn class(path: &str, needle: &str, class: &str) -> SiteClass {
    SiteClass { path: path.into(), needle: needle.into(), class: class.into(), why: "w".into() }
}

const SPAWN: &str = "a question to version control: a git spawn";
const READ: &str = "a question to version control: reads version control's files or state";

#[test]
fn zut_judge_production_site() {
    let path = "crates/a/src/b.rs";
    let fail = |reason, question| ProductionVerdict::Failure { reason, question };
    for (case, site, classes, want) in [
        ("a DotGit name filter", site("name == \".git\"", SiteKind::DotGit),
            vec![class(path, "x", "name-filter"), class(path, "name ==", "name-filter")], ProductionVerdict::NameFilter(1)),
        ("a GitState name filter", site("p.join(\"HEAD\")", SiteKind::GitState),
            vec![class(path, "join(\"HEAD\")", "name-filter")], ProductionVerdict::NameFilter(0)),
        ("a name-filter row does not list a spawn", site("Command::new(\"git\")", SiteKind::Spawn),
            vec![class(path, "Command", "name-filter")], fail(SPAWN, None)),
        ("a name-filter row on another path", site("name == \".git\"", SiteKind::DotGit),
            vec![class("crates/a/src/c.rs", "name ==", "name-filter")], fail(READ, None)),
        ("a GitState read", site("admin.join(\"commondir\")", SiteKind::GitState), vec![], fail(READ, None)),
        ("a DotGit read", site("dir.join(\".git\")", SiteKind::DotGit), vec![], fail(READ, None)),
        ("git2 and gix are spawns", site("use git2::X;", SiteKind::Git2), vec![], fail(SPAWN, None)),
        ("gix", site("gix::open(p)", SiteKind::Gix), vec![], fail(SPAWN, None)),
        ("an open question on a GitState read", site("read(&p, \"gitdir: \")", SiteKind::GitState),
            vec![class(path, "nope", "open-question"), class(path, "\"gitdir: \"", "open-question")], fail(READ, Some(1))),
        ("an open question on a spawn", site("Command::new(\"git\")", SiteKind::Spawn),
            vec![class(path, "Command", "open-question")], fail(SPAWN, Some(0))),
        ("a row of another class", site("name == \".git\"", SiteKind::DotGit),
            vec![class(path, "name ==", "other")], fail(READ, None)),
    ] {
        assert_eq!(judge_production_site(&site, &classes), want, "{case}");
    }
}
