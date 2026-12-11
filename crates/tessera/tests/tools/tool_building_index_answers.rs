//! Pins incomplete-index warnings on empty and mid-build tool answers.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use ::index::IndexOptions;
use ::server_core::anchor::RepoAnchor;
use ::server_core::projects::{OpenProjects, ProjectOpener};
use ::server_core::protocol::{ToolCall, ToolResult};
use ::shared::test_support::TempDir;
use ::store::{location::database_path, IndexCompletion, Store};
use ::tool_support::project::open_indexed_project;

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;

#[test]
fn zit_held_job_empty_answers_carry_incomplete_index() {
    let repo = IndexedRepo::new("held-empty", &[("src/lib.rs", "pub fn target() {}\n")]);
    let rows = [
        ("explore", json!({"query":"ghostWidgetFactory outbox"}), "No relevant code found for \"ghostWidgetFactory outbox\""),
        ("search", json!({"query":"zzzqqq"}), "No results found for \"zzzqqq\""),
        ("node", json!({"symbol":"zzzqqq"}), "No symbol \"zzzqqq\" found in the index"),
    ];
    let mut failures = Vec::new();
    for (held, state) in [(false, "complete"), (true, "held")] {
        if held {
            Store::open_writer(&database_path(repo.root())).unwrap().begin_index_job(1000).unwrap();
        }
        for (tool, args, prefix) in &rows {
            let result = repo.call(tool, args.clone());
            let text = &result.content[0].text;
            let ending = if held {
                "\n\nMay be missing edges: the index's last build or sync did not finish\nIndex: no revision write 1"
            } else {
                "\n\nIndex: no revision write 1"
            };
            if result.is_error || !text.starts_with(prefix) || !text.ends_with(ending) {
                failures.push(format!("{tool}/{state}: {text}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn zit_held_job_empty_blast_carries_incomplete_index() {
    let repo = BlastRepo::new("held-empty");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.commit("initial");
    repo.index();
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let call = ToolCall {
        project_path: repo.root.clone(),
        focus: Vec::new(),
        args: serde_json::Map::new(),
        anchor: RepoAnchor { launch_dir: repo.root.clone(), root: repo.root.clone(), common_dir: None },
        projects: Arc::new(OpenProjects::new(opener, None)),
    };
    let prefix = "blast radius — working tree vs HEAD (depth 2)\n  changed: 0 files in 0 areas, 0 seed symbols\n  impacted: 0 symbols in 0 areas\n\nno indexed dependents outside the changed files themselves";
    for (held, ending) in [
        (false, "\n\nIndex: no revision write 1"),
        (true, "\n\nMay be missing edges: the index's last build or sync did not finish\nIndex: no revision write 1"),
    ] {
        if held {
            Store::open_writer(&database_path(&repo.root)).unwrap().begin_index_job(1000).unwrap();
        }
        let result = ::cli::registry::tool_registry().get("blast").unwrap().call(&call).unwrap();
        assert!(!result.is_error, "held={held}: {:?}", result.content);
        assert_eq!(result.content.len(), 1, "held={held}");
        assert_eq!(result.content[0].text, format!("{prefix}{ending}"), "held={held}");
    }
}

#[test]
fn zit_held_job_json_misses_carry_incomplete_index() {
    let repo = IndexedRepo::new("held-json-misses", &[("src/lib.rs", "pub fn target() {}\n")]);
    let rows = [
        ("references", json!({"symbol":"zzzqqq"})),
        ("reachable", json!({"symbol":"zzzqqq"})),
        ("orphaned_by", json!({"symbols":["zzzqqq"]})),
        ("inline_check", json!({"symbol":"zzzqqq"})),
    ];
    let mut failures = Vec::new();
    for (held, state) in [(false, "complete"), (true, "held")] {
        if held {
            Store::open_writer(&database_path(repo.root())).unwrap().begin_index_job(1000).unwrap();
        }
        for (tool, args) in &rows {
            let result = repo.call(tool, args.clone());
            let text = &result.content[0].text;
            let parsed = serde_json::from_str::<Value>(text);
            let ok = parsed.as_ref().is_ok_and(|value| {
                let miss = value.get("candidates") == Some(&json!([]))
                    && value.get("not_found").and_then(Value::as_str).is_some_and(|message| !message.is_empty());
                let index = value.get("indexState").is_some();
                let completeness = value.get("completeness");
                let fields = value.as_object().is_some_and(|object| object.len() == if held { 4 } else { 3 });
                let marked = if held {
                    completeness == Some(&json!({"complete":false,"reasons":[{"kind":"incomplete-index","detail":"the index's last build or sync did not finish"}]}))
                        && text.find("\"completeness\"").zip(text.find("\"indexState\"")).is_some_and(|(a, b)| a < b)
                } else {
                    completeness.is_none()
                };
                miss && index && fields && marked
            });
            if result.is_error || !ok {
                failures.push(format!("{tool}/{state}: {text}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

fn explore(root: &Path, projects: &Arc<OpenProjects>) -> Result<ToolResult, String> {
    let Value::Object(args) = json!({"query":"coldBuildTarget"}) else { unreachable!() };
    let call = ToolCall {
        project_path: root.to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor { launch_dir: root.to_path_buf(), root: root.to_path_buf(), common_dir: None },
        projects: projects.clone(),
    };
    ::cli::registry::tool_registry().get("explore").unwrap().call(&call).map_err(|error| error.to_string())
}

#[test]
fn zit_explore_mid_cold_build_carries_incomplete_index() {
    let dir = TempDir::new("explore-cold-building");
    for n in 0..8 {
        std::fs::write(dir.path.join(format!("file{n}.rs")), format!("pub fn coldBuildTarget{n}() {{}}\n")).unwrap();
    }
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    let projects = Arc::new(OpenProjects::new(opener, None));
    let db = database_path(&dir.path);
    Store::open_writer(&db).unwrap().close().unwrap();
    let unrecorded = explore(&dir.path, &projects);
    let mut answers = Vec::new();
    let result = ::index::build_project_index(
        &dir.path, &db,
        &IndexOptions { threads: 1, files_per_batch: 1, ..IndexOptions::default() },
        Duration::from_secs(5),
        &mut |progress| {
            let completion = Store::open_reader(&db).unwrap().completion().unwrap();
            answers.push((format!("{:?}", progress.phase), completion, explore(&dir.path, &projects)));
        },
        None,
    ).unwrap();
    answers.push(("after build".to_string(), IndexCompletion::Complete, explore(&dir.path, &projects)));
    let mut failures = Vec::new();
    if !result.success { failures.push("cold build did not succeed".to_string()); }
    if answers.is_empty() { failures.push("no mid-build answers".to_string()); }
    let mut observed_miss = false;
    let mut observed_late = false;
    let mut observed_complete = false;
    for (phase, completion, answer) in std::iter::once(("unrecorded", IndexCompletion::Unrecorded, &unrecorded))
        .chain(answers.iter().map(|(phase, completion, answer)| (phase.as_str(), *completion, answer)))
    {
        // Complete reads must be hits with no "May be missing edges:" or "Complete." line.
        if completion != IndexCompletion::Complete && (phase == "Resolving" || phase == "Linking") { observed_late = true; }
        match answer {
            Ok(result) if result.content.len() == 1 => {
                let text = &result.content[0].text;
                if completion == IndexCompletion::Complete {
                    if result.is_error || !text.contains("Found ") || !text.contains("coldBuildTarget0")
                        || text.contains("No relevant code found") || text.contains("May be missing edges:")
                        || text.lines().any(|line| line == "Complete.")
                    {
                        failures.push(format!("{phase} {completion:?}: {text}"));
                    } else if phase != "unrecorded" && phase != "after build" {
                        observed_complete = true;
                    }
                } else {
                    if phase != "unrecorded" && !result.is_error && text.starts_with("No relevant code found for") {
                        observed_miss = true;
                    }
                    let marked = text.find("\nMay be missing edges: the index's last build or sync did not finish")
                        .zip(text.find("\nIndex:")).is_some_and(|(mark, index)| mark < index);
                    if result.is_error || !marked {
                        failures.push(format!("{phase} {completion:?}: {text}"));
                    }
                }
            }
            other => failures.push(format!("{phase} {completion:?}: {other:?}")),
        }
    }
    if !observed_miss { failures.push("no unfinished-job miss".to_string()); }
    if !observed_late { failures.push("no unfinished-job answer in Resolving or Linking".to_string()); }
    if !observed_complete { failures.push("no complete mid-build read".to_string()); }
    let all = std::iter::once(("unrecorded", IndexCompletion::Unrecorded, &unrecorded))
        .chain(answers.iter().map(|(phase, completion, answer)| (phase.as_str(), *completion, answer)))
        .map(|(phase, completion, answer)| match answer {
        Ok(result) if result.content.len() == 1 => format!("{phase} {completion:?}:\n{}", result.content[0].text),
        other => format!("{phase} {completion:?}: {other:?}"),
    }).collect::<Vec<_>>().join("\n\n");
    assert!(failures.is_empty(), "{}\n\nAll mid-build answers:\n{all}", failures.join("\n\n"));
}
