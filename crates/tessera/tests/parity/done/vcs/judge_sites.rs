//! Judges the source sites for Done 9 (a): no production code asks version control outside ccvcslib.
use super::{owning_lane, site_scope, Scope, Site, SiteClass, SiteJudgement, SiteKind};
use crate::done::Assertion;

/// The rules behind each report line (the coordinator's ruling under server spec rule 19 and MISSION Done 9); each
/// report line carries its rule's text.
const SPAWN: &str = "a question to version control: a git spawn";
const READ: &str = "a question to version control: reads version control's files or state";
const NAME_FILTER: &str = "a name test on a path: reads no version-control file or state";
const TEST: &str = "test code: exempt under server spec rule 19, not judged";
const BUILD: &str = "build script: not production code, not judged";
const OPEN: &str = "an open question, not a new finding";

/// Assertion 9a over `sites`, with `classes` (site_classes.tsv) naming the production `.git` sites that are name
/// tests and the production sites that wait on an open question. Production sites only are judged: a DotGit site
/// matched by a `name-filter` row (same path, the line holds the needle) goes to name_filters; every other production
/// site is a failure, `path:line [owner] <reason>: text`, to which a matching `open-question` row adds
/// ` (an open question, not a new finding: <why>)`, so the report names the question while the site still fails.
/// Test and build sites are listed, not judged; a class row matching no site is listed as stale, not a failure (a
/// moved site shows up as a failure anyway). 9a passes with no failure; its evidence is the failure count and the
/// failure lines joined by "; ", its owner the failures' distinct owners joined ", ", its site the first failure's.
pub fn judge_sites(sites: &[Site], classes: &[SiteClass]) -> SiteJudgement {
    let mut judgement = SiteJudgement {
        assertion: Assertion { id: "9a".into(), pass: true, evidence: String::new(), owner: String::new(), site: String::new() },
        name_filters: Vec::new(),
        tests: Vec::new(),
        builds: Vec::new(),
        stale: Vec::new(),
    };
    let mut used = vec![false; classes.len()];
    let mut failures = Vec::new();
    let mut owners: Vec<String> = Vec::new();
    for site in sites {
        let at = format!("{}:{}", site.path, site.line);
        match site_scope(&site.path) {
            Scope::Test => judgement.tests.push(format!("{at} {TEST}: {}", site.text)),
            Scope::Build => judgement.builds.push(format!("{at} {BUILD}: {}", site.text)),
            Scope::Production => {
                let matches = |c: &SiteClass, class: &str| {
                    c.class == class && c.path == site.path && site.text.contains(&c.needle)
                };
                let filter = classes.iter().position(|c| site.kind == SiteKind::DotGit && matches(c, "name-filter"));
                if let Some(index) = filter {
                    used[index] = true;
                    judgement.name_filters.push(format!("{at}: {} ({NAME_FILTER}; {})", site.text, classes[index].why));
                    continue;
                }
                let question = classes.iter().position(|c| matches(c, "open-question"));
                let note = question.map_or(String::new(), |index| {
                    used[index] = true;
                    format!(" ({OPEN}: {})", classes[index].why)
                });
                let owner = owning_lane(&site.path);
                let reason = if site.kind == SiteKind::DotGit { READ } else { SPAWN };
                failures.push(format!("{at} [{owner}] {reason}: {}{note}", site.text));
                if judgement.assertion.site.is_empty() {
                    judgement.assertion.site = at;
                }
                if !owners.contains(&owner) {
                    owners.push(owner);
                }
            }
        }
    }
    judgement.stale = classes
        .iter()
        .zip(&used)
        .filter(|(_, used)| !**used)
        .map(|(class, _)| format!("{} {}", class.path, class.needle))
        .collect();
    judgement.assertion.pass = failures.is_empty();
    judgement.assertion.evidence = match failures.len() {
        0 => "0 failures".to_string(),
        n => format!("{n} failures: {}", failures.join("; ")),
    };
    judgement.assertion.owner = owners.join(", ");
    judgement
}
